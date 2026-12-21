#include "twinpad/sdk/Client/TwinpadClient.h"

#include "twinpad/sdk/Core/TwinpadSocket.h"
#include "twinpad/sdk/Video/TwinpadH264.h"

#include <algorithm>
#include <utility>

namespace twinpad::sdk {
namespace {

// Reconexión del adaptador ante servidor ausente o reiniciado (SPEC-006 §9).
constexpr auto kReconnectDelay = std::chrono::seconds(2);

// Techo del buffer de salida: si el socket no drena, se dejan de encolar
// frames en vez de crecer sin límite. Telemetría y frames comparten cola.
constexpr size_t kMaxOutboxBytes = 8u * 1024u * 1024u;

// Pacing del bucle de red: sin datos del teléfono, este `select` es lo único
// que separa un frame publicado de su encode, porque `publishFrame` no puede
// despertarlo (avisa a `mWake`, que solo espera la rama de reconexión).
// CR-190: 15 ms añadían hasta un frame de espera antes de codificar; 3 ms
// acotan la recogida y el coste (unas 333 vueltas por segundo en reposo) no se
// nota.
constexpr int kIdleWaitMs = 3;

// Cola de líneas del host: acotada y drop-old. Un host que no drene (Cemu sin
// ventana de cámara, por ejemplo) no puede hacer crecer la memoria.
constexpr size_t kMaxHostLines = 64;
// CR-184: transiciones de teclado y lecturas NFC pendientes (drop-old).
constexpr size_t kMaxKeyboardPending = 8;
constexpr size_t kMaxNfcPending = 8;
// Bloques de audio pendientes (~20 ms cada uno a 48 kHz).
constexpr size_t kMaxAudioBlocks = 8;
// Tamaño máximo de un `game_audio_chunk` antes de base64 (CR-027).
constexpr size_t kMaxAudioChunkBytes = 16 * 1024;
constexpr uint32_t kAudioRate = 48000;
constexpr unsigned kAudioChannels = 2;

uint64_t steadyMicros() {
    return static_cast<uint64_t>(std::chrono::duration_cast<std::chrono::microseconds>(
        std::chrono::steady_clock::now().time_since_epoch()).count());
}

}  // namespace

Client::~Client() {
    stop();
}

void Client::start() {
    bool expected = false;
    if (!mRunning.compare_exchange_strong(expected, true)) {
        return;
    }
    mWorker = std::thread([this] { workerMain(); });
}

void Client::stop() {
    if (!mRunning.exchange(false)) {
        std::lock_guard lock{mMutex};
        mPendingFrame.reset();
        return;
    }
    mWake.notify_all();
    if (mWorker.joinable()) {
        mWorker.join();
    }
    std::lock_guard lock{mMutex};
    mPendingFrame.reset();
}

bool Client::publishFrame(std::vector<uint8_t> rgba, uint32_t width, uint32_t height) {
    if (!mConnected.load() || width == 0 || height == 0 ||
        rgba.size() != static_cast<size_t>(width) * height * 4) {
        return false;
    }
    {
        std::lock_guard lock{mMutex};
        mPendingFrame = Frame{std::move(rgba), width, height};
    }
    mPublished.fetch_add(1);
    mWake.notify_one();
    return true;
}

bool Client::takeInput(InputReport& out) const {
    return takeInput(1, out);
}

bool Client::takeInput(uint8_t player, InputReport& out) const {
    if (player < 1 || player > kMaxTwinpadPlayers) {
        return false;
    }
    std::lock_guard lock{mMutex};
    const size_t index = player - 1;
    if (!mHasInput[index]) {
        return false;
    }
    out = mInputs[index];
    // CR-193: el teléfono envía el táctil sobre la imagen que recibe, y esa
    // imagen es el frame de emisión con sus barras (CR-179). El adaptador lo
    // aplica sobre la imagen del juego, así que se devuelve a esa región.
    if (mTouchFrame.fitWidth != 0 && mTouchFrame.fitHeight != 0) {
        uint32_t x = out.touchX;
        uint32_t y = out.touchY;
        touchToContent(mTouchFrame.width, mTouchFrame.height,
            FitRect{mTouchFrame.fitWidth, mTouchFrame.fitHeight, mTouchFrame.fitX,
                mTouchFrame.fitY},
            x, y);
        out.touchX = static_cast<uint16_t>(x);
        out.touchY = static_cast<uint16_t>(y);
    }
    return true;
}

void Client::publishTouchFrame() {
    const FitRect& fit = mEncoder.lastFit();
    std::lock_guard lock{mMutex};
    mTouchFrame.width = mEncoder.width();
    mTouchFrame.height = mEncoder.height();
    mTouchFrame.fitX = fit.x;
    mTouchFrame.fitY = fit.y;
    mTouchFrame.fitWidth = fit.width;
    mTouchFrame.fitHeight = fit.height;
}

void Client::setMicDemand(bool on) {
    mMic.setDemand(on);
    mMicKnown = true;
    mMicRequested = on;
    mWake.notify_one();
}

size_t Client::readMic(int16_t* samples, size_t count, unsigned rate) {
    return mMic.read(samples, count, rate);
}

size_t Client::micPending() const {
    return mMic.available();
}

void Client::setKeyboardDemand(bool on, std::string_view textUtf8, unsigned maxLength) {
    {
        std::lock_guard lock{mKeyboardDemandMutex};
        mKeyboardOn = on;
        if (on) {
            mKeyboardTextUtf8.assign(textUtf8);
            mKeyboardMaxLength = maxLength;
        }
    }
    mKeyboardKnown = true;
    ++mKeyboardVersion;
    mWake.notify_one();
}

bool Client::takeKeyboard(KeyboardInput& out) const {
    std::lock_guard lock{mKeyboardQueueMutex};
    if (mKeyboardQueue.empty()) {
        return false;
    }
    out = std::move(mKeyboardQueue.front());
    mKeyboardQueue.pop_front();
    return true;
}

bool Client::takeNfc(NfcTag& out) const {
    std::lock_guard lock{mNfcQueueMutex};
    if (mNfcQueue.empty()) {
        return false;
    }
    out = std::move(mNfcQueue.front());
    mNfcQueue.pop_front();
    return true;
}

bool Client::publishRumble(const uint8_t* pattern, size_t length) {
    std::string line = BuildRumbleLine(pattern, length);
    if (line.empty()) {
        return false;
    }
    return sendLine(std::move(line));
}

bool Client::publishAudio(const int16_t* samples, size_t samplesPerChannel, unsigned channels) {
    if (!mConnected.load() || samples == nullptr || samplesPerChannel == 0 || channels == 0) {
        return false;
    }
    // El wire pide estéreo s16 LE: un bloque mono se duplica.
    std::vector<int16_t> block(samplesPerChannel * 2);
    for (size_t sample = 0; sample < samplesPerChannel; ++sample) {
        const int16_t left = samples[sample * channels];
        const int16_t right = channels > 1 ? samples[sample * channels + 1] : left;
        block[sample * 2] = left;
        block[sample * 2 + 1] = right;
    }
    {
        std::lock_guard lock{mAudioMutex};
        if (mAudioQueue.size() >= kMaxAudioBlocks) {
            mAudioQueue.pop_front();
        }
        mAudioQueue.push_back(std::move(block));
    }
    mWake.notify_one();
    return true;
}

bool Client::sendLine(std::string line) {
    if (!mConnected.load() || line.empty()) {
        return false;
    }
    {
        std::lock_guard lock{mOutLinesMutex};
        mSendLines.push_back(std::move(line));
    }
    mWake.notify_one();
    return true;
}

bool Client::takeLine(std::string& out) const {
    std::lock_guard lock{mLinesMutex};
    if (mHostLines.empty()) {
        return false;
    }
    out = mHostLines.front();
    mHostLines.pop_front();
    return true;
}

void Client::setHardwareEncoder(bool enabled) {
    mEncoder.setHardwareEnabled(enabled);
}

bool Client::hardwareEncoderActive() const {
    return mEncoder.hardwareActive();
}

void Client::pushHostLine(std::string line) {
    std::lock_guard lock{mLinesMutex};
    if (mHostLines.size() >= kMaxHostLines) {
        mHostLines.pop_front();
    }
    mHostLines.push_back(std::move(line));
}

void Client::resetConnectionState() {
    mConnected = false;
    mMic.reset();
    {
        std::lock_guard linesLock{mOutLinesMutex};
        mSendLines.clear();
    }
    {
        std::lock_guard audioLock{mAudioMutex};
        mAudioQueue.clear();
    }
    {
        std::lock_guard hostLines{mLinesMutex};
        mHostLines.clear();
    }
    {
        std::lock_guard keyboardLock{mKeyboardQueueMutex};
        mKeyboardQueue.clear();
    }
    {
        std::lock_guard nfcLock{mNfcQueueMutex};
        mNfcQueue.clear();
    }
    	std::lock_guard lock{mMutex};
	// Sin conexión no hay demanda vigente: el pad virtual se limpia en el
	// llamador y el teléfono no reanuda con una pulsación vieja.
	mHasInput = {};
	mHasSeq = {};
	mPendingFrame.reset();
}

void Client::workerMain() {
    Socket socket;
    Socket media;
    Socket audio;
    LineBuffer lines;
    std::string outbox;
    std::string mediaOutbox;
    std::string audioOutbox;
    char chunk[64 * 1024];
    uint64_t gfn = 0;
    uint64_t audioSeq = 0;
    // -1 = todavía no se envió el estado; al reconectar se reenvía.
    int micSent = -1;
    unsigned keyboardSent = 0;
    auto nextAttempt = std::chrono::steady_clock::now();
    auto nextExtraAttempt = nextAttempt;

    // Los canales extra (media 8426, audio 8422) son opcionales: si el Servidor
    // no los expone, el SDK sigue con el canal primario (NDJSON).
    const auto closeExtras = [&] {
        media.close();
        audio.close();
        mediaOutbox.clear();
        audioOutbox.clear();
    };
    const auto tryExtras = [&](const std::chrono::steady_clock::time_point& now) {
        if (now < nextExtraAttempt) {
            return;
        }
        nextExtraAttempt = now + kReconnectDelay;
        if (!media.valid() && media.connectLoopback(kMediaIpcPort)) {
            mediaOutbox = BuildMediaStartLine(mAnnounce.gameId);
            mediaOutbox.push_back('\n');
        }
        if (!audio.valid() && audio.connectLoopback(kAudioIpcPort)) {
            audioOutbox = BuildAudioStartLine(mAnnounce.gameId, kAudioRate, kAudioChannels);
            audioOutbox.push_back('\n');
        }
    };

    while (mRunning.load()) {
        if (!socket.valid()) {
            const auto now = std::chrono::steady_clock::now();
            if (now < nextAttempt) {
                std::unique_lock lock{mMutex};
                mWake.wait_for(lock, std::chrono::milliseconds(50),
                    [this] { return !mRunning.load(); });
                continue;
            }
            nextAttempt = now + kReconnectDelay;
            if (!socket.connectLoopback(mPort)) {
                continue;
            }
            closeExtras();
            nextExtraAttempt = now;
            // Conexión nueva = anuncio nuevo; `gfn` es monotónico POR conexión
            // (SPEC-003 §4), no por proceso.
            gfn = 0;
            micSent = -1;
            keyboardSent = 0;
            lines.clear();
            // Conexión nueva = el cliente que entra necesita SPS/PPS y un IDR.
            mForceIdr = true;
            outbox.assign(BuildAnnounceLine(mAnnounce));
            outbox.push_back('\n');
            mConnected = true;
            continue;
        }

        // Canales extra: se reintentan cada 2 s mientras no existan.
        tryExtras(std::chrono::steady_clock::now());

        // CR-175: la demanda de micrófono del host viaja como `mic_request`
        // canónico. Se envía al cambiar y al reconectar; el Servidor la
        // coalesce.
        if (mMicKnown.load() && outbox.size() < kMaxOutboxBytes) {
            const int wanted = mMicRequested.load() ? 1 : 0;
            if (wanted != micSent) {
                outbox += BuildMicRequestLine(wanted != 0);
                outbox.push_back('\n');
                micSent = wanted;
            }
        }

        // CR-184: demanda de teclado del juego. Se reenvía al cambiar y al
        // reconectar, con el texto vigente del form (el Servidor la coalesce).
        if (mKeyboardKnown.load() && outbox.size() < kMaxOutboxBytes) {
            const unsigned version = mKeyboardVersion.load();
            if (version != 0 && version != keyboardSent) {
                std::lock_guard lock{mKeyboardDemandMutex};
                outbox += BuildKeyboardRequestLine(mKeyboardOn, mKeyboardTextUtf8,
                    mKeyboardMaxLength);
                outbox.push_back('\n');
                keyboardSent = version;
            }
        }

        // Líneas que el host pidió enviar (demandas propias: cámara, teclado…).
        while (outbox.size() < kMaxOutboxBytes) {
            std::string line;
            {
                std::lock_guard lock{mOutLinesMutex};
                if (mSendLines.empty()) {
                    break;
                }
                line = std::move(mSendLines.front());
                mSendLines.pop_front();
            }
            outbox += line;
            outbox.push_back('\n');
        }

        // Audio del juego: un bloque pendiente por vuelta, troceado en mensajes
        // de 16 KiB (CR-027) y serializado con base64url.
        if (audio.valid() && audioOutbox.size() < kMaxOutboxBytes) {
            std::vector<int16_t> block;
            {
                std::lock_guard lock{mAudioMutex};
                if (!mAudioQueue.empty()) {
                    block = std::move(mAudioQueue.front());
                    mAudioQueue.pop_front();
                }
            }
            const auto* bytes = reinterpret_cast<const uint8_t*>(block.data());
            const size_t byteCount = block.size() * sizeof(int16_t);
            for (size_t offset = 0; offset < byteCount; offset += kMaxAudioChunkBytes) {
                const size_t amount = std::min(kMaxAudioChunkBytes, byteCount - offset);
                const uint64_t nowMs = static_cast<uint64_t>(
                    std::chrono::duration_cast<std::chrono::milliseconds>(
                        std::chrono::steady_clock::now().time_since_epoch()).count());
                audioOutbox += BuildAudioChunkLine(mAnnounce.gameId, audioSeq++, nowMs,
                    Base64UrlEncode(bytes + offset, amount));
                audioOutbox.push_back('\n');
            }
        }

        // Codificar aquí (no en el hilo de juego) y solo si la cola de salida
        // cabe: con el enlace atascado se prefiere perder frames a encolar.
        if (outbox.size() < kMaxOutboxBytes) {
            std::optional<Frame> frame;
            {
                std::lock_guard lock{mMutex};
                if (mPendingFrame) {
                    frame = std::move(mPendingFrame);
                    mPendingFrame.reset();
                }
            }
            if (frame) {
                const uint64_t encodeStartUs = steadyMicros();
                std::vector<uint8_t> annexB;
                uint64_t timestampUs = 0;
                bool idr = false;
                const bool encoded = mEncoder.encode(frame->rgba.data(), frame->width,
                    frame->height, mVideo, mForceIdr, annexB, timestampUs, idr);
                publishTouchFrame();
                if (encoded) {
                    // Si se pidió keyframe y este frame no lo llevó, se reintenta
                    // en el siguiente; una vez emitido no se vuelve a forzar.
                    mForceIdr = mForceIdr && !idr;
                    mLastEncodeUs.store(steadyMicros() - encodeStartUs);
                    mEncoded.fetch_add(1);
                    mEncodeBytes.fetch_add(annexB.size());
                    if (media.valid()) {
                        // CR-054: camino binario, sin base64 ni JSON.
                        uint8_t header[kMediaFrameHeaderBytes];
                        BuildMediaFrameHeader(header, gfn, timestampUs, idr,
                            static_cast<uint16_t>(mEncoder.width()),
                            static_cast<uint16_t>(mEncoder.height()),
                            static_cast<uint32_t>(annexB.size()));
                        mediaOutbox.append(reinterpret_cast<const char*>(header),
                            sizeof(header));
                        mediaOutbox.append(reinterpret_cast<const char*>(annexB.data()),
                            annexB.size());
                    } else {
                        outbox += BuildFrameLine(gfn, static_cast<uint16_t>(mEncoder.width()),
                            static_cast<uint16_t>(mEncoder.height()), timestampUs, idr,
                            Base64UrlEncode(annexB.data(), annexB.size()));
                        outbox.push_back('\n');
                    }
                    ++gfn;
                    mFramesSent.fetch_add(1);
                }
            }
        }

        // Pacing: select() sobre lectura (y escritura si hay algo pendiente). El
        // resultado no se usa; ambas operaciones de abajo son no bloqueantes y
        // así el bucle no depende de que select despierte por el lado correcto.
        socket.wait(true, !outbox.empty(), kIdleWaitMs);

        size_t received = 0;
        const IoStatus rx = socket.receive(chunk, sizeof(chunk), received);
        if (rx == IoStatus::Closed || rx == IoStatus::Error) {
            socket.close();
            closeExtras();
            resetConnectionState();
            continue;
        }
        if (rx == IoStatus::Ok && received > 0) {
            lines.append(chunk, received);
            std::string line;
            while (lines.next(line)) {
                if (IsForceIdrLine(line)) {
                    mForceIdr = true;
                    continue;
                }
                // CR-106: sesión de input nueva; el siguiente `input_report` abre
                // la serie aunque su `seq` vuelva a empezar.
                if (IsInputResetLine(line)) {
                    std::lock_guard lock{mMutex};
                    mHasSeq = {};
                    mHasInput = {};
                    continue;
                }
                // `video_config` es la configuración de emisión que el Servidor
                // reenvía del drawer de la app (SPEC-003 §4): aplicarla es lo
                // que permite bajar resolución o bitrate sin tocar el wire.
                VideoConfig video;
                if (ParseVideoConfig(line, video)) {
                    if (video.width != mVideo.width || video.height != mVideo.height ||
                        video.bitrateKbps != mVideo.bitrateKbps) {
                        mVideo = video;
                        // Encoder nuevo ⇒ el cliente necesita SPS/PPS y un IDR.
                        mForceIdr = true;
                    }
                    continue;
                }
                // CR-184: transición del teclado del IME a la cola del host.
                KeyboardInput key;
                if (ParseKeyboardInput(line, key)) {
                    std::lock_guard queueLock{mKeyboardQueueMutex};
                    if (mKeyboardQueue.size() >= kMaxKeyboardPending) {
                        mKeyboardQueue.pop_front();
                    }
                    mKeyboardQueue.push_back(std::move(key));
                    continue;
                }
                // CR-184: lectura NFC validada a la cola del host.
                NfcTag tag;
                if (ParseNfcTag(line, tag)) {
                    std::lock_guard queueLock{mNfcQueueMutex};
                    if (mNfcQueue.size() >= kMaxNfcPending) {
                        mNfcQueue.pop_front();
                    }
                    mNfcQueue.push_back(std::move(tag));
                    continue;
                }
                // CR-175: PCM del micrófono del teléfono; solo se conserva con
                // demanda vigente (MicBuffer::push lo comprueba).
                std::vector<int16_t> pcm;
                if (ParseMicChunk(line, pcm)) {
                    mMic.push(pcm.data(), pcm.size());
                    // El host que lleve su propia cola (Cemu) lo recibe tal cual.
                    pushHostLine(line);
                    continue;
                }
                InputReport report;
                if (!ParseInputReport(line, report)) {
                    // Línea que solo entiende el host: se entrega por `takeLine`.
                    pushHostLine(line);
                    continue;
                }
                std::lock_guard lock{mMutex};
                // El orden lo determina `seq` (SPEC-004 R2) por jugador: un
                // repetido o un reporte viejo no reemplaza al vigente.
                if (report.player > kMaxTwinpadPlayers) {
                    continue;
                }
                const size_t playerIndex = report.player - 1;
                if (mHasSeq[playerIndex] &&
                    static_cast<int32_t>(report.seq - mLastSeq[playerIndex]) <= 0) {
                    continue;
                }
                mLastSeq[playerIndex] = report.seq;
                mHasSeq[playerIndex] = true;
                mInputs[playerIndex] = report;
                mHasInput[playerIndex] = true;
            }
        }

        if (!outbox.empty()) {
            size_t sent = 0;
            const IoStatus tx = socket.send(outbox.data(), outbox.size(), sent);
            if (tx == IoStatus::Error || tx == IoStatus::Closed) {
                socket.close();
                closeExtras();
                resetConnectionState();
                continue;
            }
            if (sent > 0) {
                outbox.erase(0, sent);
            }
        }
        if (media.valid() && !mediaOutbox.empty()) {
            size_t sent = 0;
            const IoStatus tx = media.send(mediaOutbox.data(), mediaOutbox.size(), sent);
            if (tx == IoStatus::Error || tx == IoStatus::Closed) {
                // Canal muerto: los siguientes frames vuelven al NDJSON.
                media.close();
                mediaOutbox.clear();
            } else if (sent > 0) {
                mediaOutbox.erase(0, sent);
            }
        }
        if (audio.valid() && !audioOutbox.empty()) {
            size_t sent = 0;
            const IoStatus tx = audio.send(audioOutbox.data(), audioOutbox.size(), sent);
            if (tx == IoStatus::Error || tx == IoStatus::Closed) {
                audio.close();
                audioOutbox.clear();
            } else if (sent > 0) {
                audioOutbox.erase(0, sent);
            }
        }
    }

    socket.close();
    closeExtras();
    resetConnectionState();
}

}  // namespace twinpad::sdk
