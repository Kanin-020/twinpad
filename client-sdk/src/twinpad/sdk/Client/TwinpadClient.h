#pragma once

#include "twinpad/sdk/Client/TwinpadMic.h"
#include "twinpad/sdk/Core/TwinpadProtocol.h"
#include "twinpad/sdk/Video/TwinpadH264.h"

#include <array>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdint>
#include <deque>
#include <mutex>
#include <optional>
#include <string>
#include <thread>
#include <vector>

// Cliente del canal primario del Servidor Twinpad (loopback 8421). Un solo
// hilo de red hace todo (conectar, leer, codificar, escribir) para que no haya
// carreras entre canales y el hilo de juego nunca espere por un socket:
//
//   hilo de juego  --publishFrame()-->  [cola de 1 frame, drop-old]
//                                          |
//   hilo de red    <---- toma el frame ---+
//                  codifica H.264, base64url, escribe la línea `game_frame`
//                  lee `input_report` / `video_force_idr` y deja el último
//                  snapshot
//                                          |
//   hilo de juego  <----takeInput()--------+
//
// La vida del anuncio es la conexión (liveness de SPEC-006 §6): al caer el
// servidor se reintenta cada 2 s y se re-anuncia; mientras tanto el pad del
// teléfono queda limpio.
namespace twinpad::sdk {

class Client {
public:
    // `port` = canal IPC del Servidor (ADR-008). Un host puede apuntar a otro
    // puerto (configuración propia); 0 toma el del protocolo.
    explicit Client(Announce announce = Announce{}, uint16_t port = kGameIpcPort)
        : mAnnounce(std::move(announce)), mPort(port != 0 ? port : kGameIpcPort) {}
    ~Client();

    Client(const Client&) = delete;
    Client& operator=(const Client&) = delete;

    // Idempotente. Arranca el hilo de red, que no conecta hasta el primer tick.
    void start();
    // Detiene y espera al hilo. Seguro aunque nunca se haya llamado a start().
    void stop();

    // Ofrece un frame del panel. Sustituye al pendiente (drop-old): si el hilo
    // de red no da abasto, la Segunda pantalla se pierde frames, nunca se
    // acumulan. Devuelve false si no hay conexión o el frame no tiene tamaño.
    bool publishFrame(std::vector<uint8_t> rgba, uint32_t width, uint32_t height);

    // Último snapshot aceptado del jugador 1. Devuelve false antes del primer
    // reporte y tras una desconexión (el llamador debe limpiar el pad virtual).
    bool takeInput(InputReport& out) const;
    // CR-174: snapshot del jugador indicado (1..4).
    bool takeInput(uint8_t player, InputReport& out) const;

    // CR-175: demanda de micrófono del host. El hilo de red publica
    // `mic_request` en la próxima vuelta (y al reconectar). Cambiarla descarta
    // el PCM pendiente para no reproducir audio de una demanda anterior.
    void setMicDemand(bool on);
    // Consume PCM s16 de la cola del micrófono; 0 si no hay demanda vigente.
    size_t readMic(int16_t* samples, size_t count, unsigned rate);
    size_t micPending() const;

    // CR-184: demanda del teclado del juego. `textUtf8` es el texto vigente del
    // form; el SDK lo serializa en base64url dentro de `keyboard_request` y lo
    // reenvía al reconectar. `maxLength` 1…4096.
    void setKeyboardDemand(bool on, std::string_view textUtf8, unsigned maxLength);
    // CR-184: transiciones `keyboard_input` (FIFO cap 8, drop-old).
    bool takeKeyboard(KeyboardInput& out) const;
    // CR-184: lectura NFC validada (`amiibo_tag` del wire; FIFO cap 8).
    bool takeNfc(NfcTag& out) const;
    // CR-184: `rumble` del juego hacia el teléfono (0…120 B; 0 = parar).
    bool publishRumble(const uint8_t* pattern, size_t length);

    // CR-027/CR-030: audio del juego hacia el canal 8422. `samplesPerChannel` en
    // la tasa de la sesión (48 kHz); el bloque se intercala a estéreo s16 LE y se
    // trocea en el hilo de red. Drop-old de 8 bloques si el socket no drena.
    bool publishAudio(const int16_t* samples, size_t samplesPerChannel, unsigned channels);

    // Línea NDJSON suelta por el canal primario (por ejemplo la demanda
    // `camera_request`, que solo conoce el host). Devuelve false si no hay
    // conexión.
    bool sendLine(std::string line);

    // Línea que el SDK no consume (`camera_frame`, `video_stage_stats`,
    // `games_available`…). Cola acotada con drop-old: el host la vacía en su
    // bucle de frame.
    bool takeLine(std::string& out) const;

    // Fuerza un IDR en el siguiente frame codificado (CR-051).
    void requestKeyframe() { mForceIdr = true; }

    // Preferencia interna del backend (hosts/pruebas). Cemu no la expone: allí
    // el intento hardware es fijo (CR-186). Cambiarla recrea el encoder en el
    // siguiente frame.
    void setHardwareEncoder(bool enabled);

    bool connected() const { return mConnected.load(); }
    uint64_t framesSent() const { return mFramesSent.load(); }
    bool hardwareEncoderActive() const;

    // Telemetría del pipeline (diagnóstico del adaptador): cuadros ofrecidos por
    // la captura, cuadros codificados, bytes de access units y duración del
    // último encode.
    struct Stats {
        uint64_t published = 0;
        uint64_t encoded = 0;
        uint64_t bytes = 0;
        uint64_t lastEncodeUs = 0;
    };
    Stats stats() const {
        return Stats{mPublished.load(), mEncoded.load(), mEncodeBytes.load(), mLastEncodeUs.load()};
    }

private:
    struct Frame {
        std::vector<uint8_t> rgba;
        uint32_t width = 0;
        uint32_t height = 0;
    };

    // Encuadre vigente del stream: marco emitido y región del contenido dentro
    // de él (CR-193). Protegido por `mMutex`.
    struct TouchFrame {
        uint32_t width = 0;
        uint32_t height = 0;
        uint32_t fitX = 0;
        uint32_t fitY = 0;
        uint32_t fitWidth = 0;
        uint32_t fitHeight = 0;
    };

    void workerMain();
    void resetConnectionState();
    void pushHostLine(std::string line);
    // CR-193: publica el encuadre del último frame emitido para que
    // `takeInput` devuelva el táctil a la imagen del juego.
    void publishTouchFrame();

    mutable std::mutex mMutex;
    std::condition_variable mWake;
    std::optional<Frame> mPendingFrame;
    TouchFrame mTouchFrame;
    // CR-174: un snapshot y una serie `seq` por jugador.
    std::array<InputReport, kMaxTwinpadPlayers> mInputs{};
    std::array<bool, kMaxTwinpadPlayers> mHasInput{};
    std::array<uint32_t, kMaxTwinpadPlayers> mLastSeq{};
    std::array<bool, kMaxTwinpadPlayers> mHasSeq{};

    // Líneas que el host consume (acotada, drop-old).
    mutable std::mutex mLinesMutex;
    mutable std::deque<std::string> mHostLines;
    // Líneas que el host encola hacia el Servidor.
    mutable std::mutex mOutLinesMutex;
    std::deque<std::string> mSendLines;
    // Audio pendiente: bloques estéreo s16 ya intercalados.
    mutable std::mutex mAudioMutex;
    std::deque<std::vector<int16_t>> mAudioQueue;

    // CR-184: demanda de teclado (texto vigente) y su versión para reenviar.
    mutable std::mutex mKeyboardDemandMutex;
    std::string mKeyboardTextUtf8;
    unsigned mKeyboardMaxLength = 0;
    bool mKeyboardOn = false;
    std::atomic<bool> mKeyboardKnown{false};
    std::atomic<unsigned> mKeyboardVersion{0};
    // CR-184: transiciones de teclado y lecturas NFC pendientes (drop-old).
    mutable std::mutex mKeyboardQueueMutex;
    mutable std::deque<KeyboardInput> mKeyboardQueue;
    mutable std::mutex mNfcQueueMutex;
    mutable std::deque<NfcTag> mNfcQueue;

    // CR-175: demanda de micrófono y cola alimentada por `mic_chunk`.
    MicBuffer mMic;
    std::atomic<bool> mMicKnown{false};
    std::atomic<bool> mMicRequested{false};

    std::atomic<bool> mRunning{false};
    std::atomic<bool> mConnected{false};
    std::atomic<uint64_t> mFramesSent{0};
    std::atomic<uint64_t> mPublished{0};
    std::atomic<uint64_t> mEncoded{0};
    std::atomic<uint64_t> mEncodeBytes{0};
    std::atomic<uint64_t> mLastEncodeUs{0};
    std::thread mWorker;

    // Solo los toca el hilo de red: el frame se codifica en él y la petición de
    // keyframe llega por su propia lectura del socket.
    H264Encoder mEncoder;
    bool mForceIdr = true;
    // Identidad que viaja en el anuncio de cada conexión (SPEC-006 §7).
    const Announce mAnnounce;
    const uint16_t mPort;
    // Última `video_config` de la sesión (SPEC-003 §4): resolución de emisión y
    // bitrate que el drawer de la app pidió. Por defecto, panel nativo a
    // 8.000 kbps — el mismo valor que anuncia el Servidor.
    VideoConfig mVideo;
};

}  // namespace twinpad::sdk
