// TEST-0291 — SDK de integración (CR-180): el anuncio se construye con la
// identidad del host y sus capabilities, el encuadre de CR-179 vive dentro de
// la librería y la frontera C rechaza lo que el contrato no admite.
//
// Se ejecuta suelto, sin Servidor ni emulador: cubre el wire y la fachada.

#include "twinpad_client.h"

#include "twinpad/sdk/Core/TwinpadProtocol.h"
#include "twinpad/sdk/Core/TwinpadSocket.h"
#include "twinpad/sdk/Video/TwinpadConvert.h"
#include "twinpad/sdk/Video/TwinpadH264.h"
#include "twinpad/sdk/Video/TwinpadScale.h"

#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <string>
#include <thread>
#include <tuple>
#include <vector>

#ifndef _WIN32
#include <arpa/inet.h>
#include <csignal>
#include <netinet/in.h>
#include <sys/socket.h>
#include <unistd.h>
#endif

namespace {

int failures = 0;

void expect(bool condition, const char* what) {
    std::printf("%s %s\n", condition ? "OK  " : "FAIL", what);
    if (!condition)
        ++failures;
}

void test_announce() {
    twinpad::sdk::Announce announce;
    announce.gameId = "dusklight";
    announce.gameName = "Dusklight";
    announce.capabilities = "\"second_screen\"";
    announce.inputConsumption = true;

    const std::string line = twinpad::sdk::BuildAnnounceLine(announce);
    expect(line == "{\"type\":\"game_announce\",\"game_id\":\"dusklight\",\"game_name\":"
            "\"Dusklight\",\"capabilities\":[\"second_screen\",\"input_consumption\"]}",
        "anuncio con identidad, capability y input_consumption");

    // Sin consumo propio el Servidor espeja el input en el mando virtual.
    announce.inputConsumption = false;
    const std::string plain = twinpad::sdk::BuildAnnounceLine(announce);
    expect(plain.find("input_consumption") == std::string::npos,
        "sin input_consumption cuando el host no consume el input");

    // Sin capabilities declaradas la lista queda vacía, no ausente.
    announce.capabilities = "";
    expect(twinpad::sdk::BuildAnnounceLine(announce).find("\"capabilities\":[]") !=
            std::string::npos,
        "lista de capabilities vacía sin elementos");
}

void test_input_report() {
    twinpad::sdk::InputReport report;
    const std::string line = "{\"type\":\"input_report\",\"seq\":7,\"stick_lx\":-127,"
                             "\"stick_ly\":127,\"stick_rx\":0,\"stick_ry\":0,\"dpad\":8,"
                             "\"buttons\":1,\"trigger_l2\":255,\"trigger_r2\":0,"
                             "\"touch_x\":65535,\"touch_y\":0,\"touch_pressed\":true}";
    expect(twinpad::sdk::ParseInputReport(line, report), "input_report válido se parsea");
    expect(report.seq == 7 && report.stickLx == -127 && report.buttons == 1 &&
            report.triggerL2 == 255 && report.touchX == 65535 && report.touchPressed,
        "campos del input_report en la convención del wire");

    const std::string motion =
        "{\"type\":\"input_report\",\"seq\":8,\"stick_lx\":0,\"stick_ly\":0,\"stick_rx\":0,"
        "\"stick_ry\":0,\"dpad\":8,\"buttons\":0,\"trigger_l2\":0,\"trigger_r2\":0,"
        "\"touch_x\":0,\"touch_y\":0,\"touch_pressed\":false,\"motion\":{"
        "\"timestamp_us\":1700000000123456,\"accel\":[0.5,-9.81,1],\"gyro\":[0,-0.25,2.5e-3]}}";
    expect(twinpad::sdk::ParseInputReport(motion, report), "input_report con motion se parsea");
    expect(report.hasMotion && report.motionTimestampUs == 1700000000123456ULL &&
            report.accel[1] == -9.81f && report.gyro[1] == -0.25f &&
            report.gyro[2] == 0.0025f,
        "inercia conservada en las unidades del wire");

    const std::string partial =
        "{\"type\":\"input_report\",\"seq\":9,\"stick_lx\":0,\"stick_ly\":0,\"stick_rx\":0,"
        "\"stick_ry\":0,\"dpad\":8,\"buttons\":0,\"trigger_l2\":0,\"trigger_r2\":0,"
        "\"touch_x\":0,\"touch_y\":0,\"touch_pressed\":false,\"motion\":{"
        "\"timestamp_us\":1,\"accel\":[0,0,0]}}";
    expect(!twinpad::sdk::ParseInputReport(partial, report),
        "motion sin gyro = línea inválida");

    const std::string alien = "{\"type\":\"input_report\",\"seq\":7,\"stick_lx\":0,"
                              "\"stick_ly\":0,\"stick_rx\":0,\"stick_ry\":0,\"dpad\":8,"
                              "\"buttons\":0,\"trigger_l2\":0,\"trigger_r2\":0,\"touch_x\":0,"
                              "\"touch_y\":0,\"touch_pressed\":false,\"turbo\":1}";
    expect(!twinpad::sdk::ParseInputReport(alien, report), "campo desconocido = línea inválida");
}

void test_mic() {
    expect(twinpad::sdk::BuildMicRequestLine(true) ==
            "{\"type\":\"mic_request\",\"on\":true}",
        "mic_request on canónico");

    // El wire admite bloques de 32…32000 muestras (SPEC-006 §4).
    int16_t pcm[32] = {};
    pcm[0] = 1;
    pcm[1] = -2;
    pcm[2] = 300;
    pcm[31] = -32768;
    const std::string data = twinpad::sdk::Base64UrlEncode(
        reinterpret_cast<const uint8_t*>(pcm), sizeof(pcm));
    std::vector<int16_t> out;
    const std::string line = "{\"type\":\"mic_chunk\",\"samples\":32,\"data\":\"" + data + "\"}";
    expect(twinpad::sdk::ParseMicChunk(line, out), "mic_chunk válido se parsea");
    expect(out.size() == 32 && out[0] == 1 && out[1] == -2 && out[2] == 300 &&
            out[31] == -32768,
        "PCM s16 little-endian del wire");

    const std::string wrongCount = "{\"type\":\"mic_chunk\",\"samples\":64,\"data\":\"" + data +
        "\"}";
    expect(!twinpad::sdk::ParseMicChunk(wrongCount, out),
        "samples que no cuadran con los bytes = línea inválida");
}

void test_framing() {
    // CR-179: 4:3 dentro de un marco 16:9 se centra con barras, nunca se estira.
    const twinpad::sdk::FitRect fit = twinpad::sdk::fitPreservingAspect(256, 192, 1920, 1080);
    expect(fit.width == 1440 && fit.height == 1080 && fit.x == 240 && fit.y == 0,
        "4:3 en 1080p se encuadra 1440x1080 centrado");
    const twinpad::sdk::FitRect tall = twinpad::sdk::fitPreservingAspect(256, 384, 1920, 1080);
    expect(tall.width == 720 && tall.height == 1080 && tall.x == 600,
        "2:3 en 1080p conserva su forma");
}

void test_frontier() {
    twinpad_client_config config{};
    config.game_id = "DuskLight";
    config.game_name = "Dusklight";
    expect(twinpad_client_create(&config) == nullptr, "game_id fuera de [a-z0-9_.-] se rechaza");

    config.game_id = "dusklight";
    config.game_name = "";
    expect(twinpad_client_create(&config) == nullptr, "game_name vacío se rechaza");

    config.game_name = "Dusklight";
    config.capabilities = "\"second_screen\"";
    config.input_consumption = 1;
    // Puerto propio: el test nunca debe anunciarse a un Servidor vivo.
    config.ipc_port = 8471;
    twinpad_client* client = twinpad_client_create(&config);
    expect(client != nullptr, "config válido crea el cliente");
    expect(twinpad_client_connected(client) == 0, "sin start no hay conexión");
    expect(twinpad_client_frames_sent(client) == 0, "sin conexión no hay frames enviados");
    expect(TWINPAD_BUTTON_A == 1u && TWINPAD_BUTTON_START == (1u << 8) &&
            TWINPAD_DPAD_NEUTRAL == 8u,
        "los bits de botón y el d-pad neutro son los del wire");
    expect(twinpad_client_publish_frame(client, nullptr, 4, 4) == 0, "frame nulo se rechaza");

    const uint8_t rgba[4 * 4 * 4] = {};
    expect(twinpad_client_publish_frame(client, rgba, 4, 4) == 0,
        "frame sin conexión no se acepta");

    twinpad_input input{};
    expect(twinpad_client_take_input(client, 0, &input) == 0, "jugador 0 está fuera de rango");
    expect(twinpad_client_take_input(client, TWINPAD_CLIENT_MAX_PLAYERS + 1, &input) == 0,
        "jugador fuera del máximo está fuera de rango");
    expect(twinpad_client_take_input(client, 1, &input) == 0, "sin reporte no hay snapshot");

    int16_t pcm[32] = {};
    expect(twinpad_client_read_mic(client, pcm, 32, 0) == 0,
        "sin demanda de micrófono no hay PCM");
    twinpad_client_set_mic_demand(client, 1);
    twinpad_client_set_mic_demand(client, 0);

    expect(twinpad_client_start(client) == 1, "start arranca el hilo");
    twinpad_client_stop(client);
    expect(twinpad_client_connected(client) == 0, "stop deja el cliente desconectado");
    twinpad_client_destroy(client);
    twinpad_client_destroy(nullptr);
    expect(true, "destroy acepta NULL");
}

// CR-182: con los canales de Cemu dentro del SDK, el framing binario y las
// líneas de audio las emite la librería y no el adaptador.
void test_media_channel() {
    uint8_t header[twinpad::sdk::kMediaFrameHeaderBytes];
    twinpad::sdk::BuildMediaFrameHeader(header, 0x0102030405060708ULL, 123456789ULL, true,
        1920, 1080, 4096);

    const auto u16 = [&](size_t offset) {
        return static_cast<uint16_t>(header[offset] | (header[offset + 1] << 8));
    };
    const auto u32 = [&](size_t offset) {
        return static_cast<uint32_t>(header[offset]) |
            (static_cast<uint32_t>(header[offset + 1]) << 8) |
            (static_cast<uint32_t>(header[offset + 2]) << 16) |
            (static_cast<uint32_t>(header[offset + 3]) << 24);
    };
    const auto u64 = [&](size_t offset) {
        uint64_t value = 0;
        for (size_t byte = 0; byte < 8; ++byte) {
            value |= static_cast<uint64_t>(header[offset + byte]) << (8 * byte);
        }
        return value;
    };

    expect(u16(0) == 0x5457 && u64(2) == 0x0102030405060708ULL && u64(10) == 123456789ULL &&
            header[18] == 1 && u16(19) == 1920 && u16(21) == 1080 && u32(23) == 4096 &&
            header[27] == 1,
        "header media little-endian de 32 bytes");
    expect(header[28] == 0 && header[31] == 0, "reservado del header media a cero");

    expect(twinpad::sdk::BuildMediaStartLine("cemu") ==
            "{\"type\":\"game_media_start\",\"game_id\":\"cemu\"}",
        "game_media_start con game_id");
    expect(twinpad::sdk::BuildAudioStartLine("cemu", 48000, 2) ==
            "{\"type\":\"game_audio_start\",\"game_id\":\"cemu\",\"rate\":48000,"
            "\"channels\":2,\"sample_fmt\":\"s16le\"}",
        "game_audio_start con rate, canales y formato");
    expect(twinpad::sdk::BuildAudioStopLine("cemu") ==
            "{\"type\":\"game_audio_stop\",\"game_id\":\"cemu\"}",
        "game_audio_stop con game_id");
    expect(twinpad::sdk::BuildAudioChunkLine("cemu", 3, 1500, "AQID") ==
            "{\"type\":\"game_audio_chunk\",\"game_id\":\"cemu\",\"seq\":3,"
            "\"ts\":1500,\"data\":\"AQID\"}",
        "game_audio_chunk con seq, ts y data base64url");
    expect(twinpad::sdk::kAudioIpcPort == 8422 && twinpad::sdk::kMediaIpcPort == 8426,
        "puertos de audio y media de la sesión");
}

void test_host_lines() {
    expect(twinpad::sdk::IsInputResetLine("{\"type\":\"input_reset\"}") ,
        "input_reset se reconoce");
    expect(!twinpad::sdk::IsInputResetLine("{\"type\":\"input_report\",\"seq\":1}"),
        "input_report no se confunde con input_reset");

    twinpad_client_config config{};
    config.game_id = "cemu";
    config.game_name = "Cemu";
    twinpad_client* client = twinpad_client_create(&config);
    if (client == nullptr) {
        expect(false, "cliente para las líneas del host");
        return;
    }

    char line[256];
    std::string text;
    expect(twinpad_client_take_line(client, line, sizeof(line)) == 0,
        "sin conexión no hay líneas del host");
    expect(twinpad_client_send_line(client, "{\"type\":\"camera_request\"}") == 0,
        "sin conexión send_line no encola");
    expect(twinpad_client_send_line(client, nullptr) == 0 && twinpad_client_send_line(client, "") == 0,
        "send_line rechaza cadenas vacías");
    const int16_t pcm[2] = {1, -1};
    expect(twinpad_client_publish_audio(client, pcm, 1, 2) == 0,
        "sin conexión publish_audio devuelve 0");
    expect(twinpad_client_mic_pending(client) == 0 && twinpad_client_mic_pending(nullptr) == 0,
        "sin demanda la cola de micrófono no tiene muestras (y acepta NULL)");
    expect(twinpad_client_hardware_encoder_active(client) == 0,
        "sin encoder el backend por hardware no está activo");
    twinpad_client_set_hardware_encoder(client, 0);
    twinpad_client_set_hardware_encoder(client, 1);
    twinpad_client_set_hardware_encoder(client, 0);
    expect(twinpad_client_hardware_encoder_active(client) == 0,
        "cambiar la preferencia no activa el backend sin conexión");
    expect(twinpad_client_take_line(nullptr, line, sizeof(line)) == 0 &&
            twinpad_client_publish_audio(nullptr, pcm, 1, 2) == 0 &&
            twinpad_client_send_line(nullptr, "x") == 0 &&
            twinpad_client_hardware_encoder_active(nullptr) == 0,
        "la frontera acepta NULL en los canales y la telemetría del encoder");
    // CR-182 (CR-051): pedir IDR sin conexión es inocuo y no rompe la frontera.
    twinpad_client_request_keyframe(client);
    twinpad_client_request_keyframe(nullptr);
    // CR-184: sin conexión los canales de dispositivo no entregan ni encolan.
    const uint8_t pattern[3] = {1, 2, 3};
    twinpad_keyboard_input keyboard{};
    twinpad_nfc_tag nfc{};
    expect(twinpad_client_take_keyboard(client, &keyboard) == 0 &&
            twinpad_client_take_keyboard(nullptr, &keyboard) == 0 &&
            twinpad_client_take_keyboard(client, nullptr) == 0,
        "sin conexión no hay keyboard_input (y la frontera acepta NULL)");
    expect(twinpad_client_take_nfc(client, &nfc) == 0 &&
            twinpad_client_take_nfc(nullptr, &nfc) == 0,
        "sin conexión no hay lectura NFC (y la frontera acepta NULL)");
    expect(twinpad_client_publish_rumble(client, pattern, 3) == 0 &&
            twinpad_client_publish_rumble(nullptr, pattern, 3) == 0 &&
            twinpad_client_publish_rumble(client, nullptr, 121) == 0,
        "el rumble sin conexión no encola y rechaza patrones fuera de rango");
    char lineBuffer[512];
    expect(twinpad_client_build_keyboard_request_line(1, "hola", 4, 24, lineBuffer,
               sizeof(lineBuffer)) > 0 && std::string(lineBuffer).find("aG9sYQ") != std::string::npos,
        "la línea de teclado se puede construir por la frontera");
    expect(twinpad_client_build_stats_line(5000, 0, 320, 240, 320, 240, "", "",
               lineBuffer, sizeof(lineBuffer)) > 0 &&
            std::string(lineBuffer).rfind("{\"type\":\"video_stage_stats\"", 0) == 0,
        "la línea de video_stage_stats se puede construir por la frontera");
    twinpad_client_destroy(client);
}

// TEST-073/TEST-082 (CR-182): el encoder vive ahora en el SDK, así que la
// verificación de SPS/PPS/IDR, del perfil Baseline/Main <= 4.2 y del
// timestamp monotónico se hace aquí, no en el adaptador.
void test_h264_encoder() {
    twinpad::sdk::H264Encoder encoder;
    encoder.setHardwareEnabled(false);
    twinpad::sdk::VideoConfig config;
    config.width = 64;
    config.height = 64;
    config.bitrateKbps = 4000;

    std::vector<uint8_t> rgba(64 * 64 * 4);
    for (size_t index = 0; index < rgba.size(); ++index) {
        rgba[index] = static_cast<uint8_t>((index * 37 + index / 19) % 256);
    }

    const auto inspect = [](const std::vector<uint8_t>& bytes) {
        bool sps = false;
        bool pps = false;
        bool idr = false;
        bool compliant = false;
        size_t index = 0;
        size_t prefix = 0;
        while (index < bytes.size()) {
            const size_t start = twinpad::sdk::hw::FindAnnexBStartCode(bytes.data(), bytes.size(), index, prefix);
            if (start == std::string::npos) {
                break;
            }
            const size_t header = start + prefix;
            if (header >= bytes.size()) {
                break;
            }
            const uint8_t type = bytes[header] & 0x1F;
            sps = sps || type == 7;
            pps = pps || type == 8;
            idr = idr || type == 5;
            if (type == 7 && header + 3 < bytes.size()) {
                const uint8_t profile = bytes[header + 1];
                const uint8_t level = bytes[header + 3];
                compliant = compliant ||
                    ((profile == 66 || profile == 77) && level != 0 && level <= 42);
            }
            index = header;
        }
        return std::tuple{sps, pps, idr, compliant};
    };

    std::vector<uint8_t> annexB;
    uint64_t timestampUs = 0;
    bool idr = false;
    const bool first = encoder.encode(rgba.data(), 64, 64, config, true, annexB, timestampUs, idr);
    expect(first, "OpenH264 codifica el primer frame");
    if (first) {
        const auto [sps, pps, keyframe, compliant] = inspect(annexB);
        expect(idr && keyframe && sps && pps, "la AU inicial lleva SPS/PPS e IDR");
        expect(compliant, "perfil Baseline/Main con nivel <= 4.2");
    }
    expect(!encoder.hardwareActive(), "sin backend hardware el encoder es OpenH264");

    std::vector<uint8_t> secondAu;
    uint64_t secondTimestamp = 0;
    bool secondIdr = false;
    const bool second = encoder.encode(rgba.data(), 64, 64, config, false, secondAu,
        secondTimestamp, secondIdr);
    expect(second && secondTimestamp >= timestampUs,
        "el timestamp del encoder es monotónico");

    encoder.setHardwareEnabled(false);
    expect(!encoder.hardwareActive(), "la preferencia CPU deja el backend hardware inactivo");
}


// TEST-0296 (CR-192): la conversión de una pasada (RGBA → I420/NV12 con el
// encuadre aplicado al vuelo) debe dar los mismos valores que la ruta anterior
// de tres pasos: escala nearest al marco, conversión BT.601 de rango limitado y
// barras negras (Y 16, croma 128). Un cambio de valor aquí se vería como color
// distinto en el teléfono.
void test_frame_conversion_matches_reference() {
    constexpr uint32_t kSrcWidth = 8;
    constexpr uint32_t kSrcHeight = 6;
    constexpr uint32_t kDstWidth = 16;
    constexpr uint32_t kDstHeight = 12;
    std::vector<uint8_t> rgba(static_cast<size_t>(kSrcWidth) * kSrcHeight * 4);
    for (size_t index = 0; index < rgba.size(); index += 4) {
        rgba[index] = static_cast<uint8_t>(index % 250);
        rgba[index + 1] = static_cast<uint8_t>((index * 3) % 250);
        rgba[index + 2] = static_cast<uint8_t>((index * 7) % 250);
        rgba[index + 3] = 255;
    }

    // Referencia: RGBA escalado con el encuadre y luego conversión a I420.
    const twinpad::sdk::FitRect fit = twinpad::sdk::fitPreservingAspect(
        kSrcWidth, kSrcHeight, kDstWidth, kDstHeight);
    std::vector<uint8_t> letterboxed;
    twinpad::sdk::letterboxRgba(rgba.data(), kSrcWidth, kSrcHeight, kDstWidth, kDstHeight, fit,
        letterboxed);
    const size_t lumaSize = static_cast<size_t>(kDstWidth) * kDstHeight;
    const size_t chromaSize = lumaSize / 4;
    std::vector<uint8_t> reference(lumaSize + chromaSize * 2, 0);
    for (uint32_t row = 0; row < kDstHeight; ++row) {
        const uint8_t* src = letterboxed.data() + static_cast<size_t>(row) * kDstWidth * 4;
        for (uint32_t col = 0; col < kDstWidth; ++col) {
            const int r = src[col * 4 + 0];
            const int g = src[col * 4 + 1];
            const int b = src[col * 4 + 2];
            reference[static_cast<size_t>(row) * kDstWidth + col] = static_cast<uint8_t>(
                std::clamp(((66 * r + 129 * g + 25 * b + 128) >> 8) + 16, 0, 255));
        }
    }
    for (uint32_t row = 0; row < kDstHeight; row += 2) {
        for (uint32_t col = 0; col < kDstWidth; col += 2) {
            int r = 0;
            int g = 0;
            int b = 0;
            for (uint32_t dy = 0; dy < 2; ++dy) {
                for (uint32_t dx = 0; dx < 2; ++dx) {
                    const uint8_t* pixel = letterboxed.data() +
                        (static_cast<size_t>(row + dy) * kDstWidth + col + dx) * 4;
                    r += pixel[0];
                    g += pixel[1];
                    b += pixel[2];
                }
            }
            const size_t chromaIndex = static_cast<size_t>(row / 2) * (kDstWidth / 2) + col / 2;
            reference[lumaSize + chromaIndex] = static_cast<uint8_t>(
                std::clamp(((-38 * r - 74 * g + 112 * b + 512) >> 10) + 128, 0, 255));
            reference[lumaSize + chromaSize + chromaIndex] = static_cast<uint8_t>(
                std::clamp(((112 * r - 94 * g - 18 * b + 512) >> 10) + 128, 0, 255));
        }
    }

    std::vector<uint8_t> produced;
    twinpad::sdk::convertRgbaToPlanar(rgba.data(), kSrcWidth, kSrcHeight, kDstWidth, kDstHeight,
        fit, false, 4, produced);
    expect(produced.size() == reference.size(), "la conversión emite luma + dos planos de croma");
    expect(produced == reference, "I420 de una pasada = escala + conversión de referencia");

    // La ruta NV12 intercambia U y V dentro de cada par de bytes de croma.
    std::vector<uint8_t> nv12;
    twinpad::sdk::convertRgbaToPlanar(rgba.data(), kSrcWidth, kSrcHeight, kDstWidth, kDstHeight,
        fit, true, 4, nv12);
    std::vector<uint8_t> expectedNv12 = reference;
    for (size_t index = 0; index < chromaSize; ++index) {
        expectedNv12[lumaSize + index * 2] = reference[lumaSize + index];
        expectedNv12[lumaSize + index * 2 + 1] = reference[lumaSize + chromaSize + index];
    }
    expect(nv12 == expectedNv12, "NV12 sale intercalado con el mismo croma");

    // Con barras (origen 8x6 en un marco 24x10: contenido 13x10 imposible a
    // pares, así que el encuadre deja columnas negras) el relleno es negro de
    // rango limitado y el croma de los bloques mixtos es el de la referencia.
    constexpr uint32_t kBarWidth = 24;
    constexpr uint32_t kBarHeight = 10;
    const twinpad::sdk::FitRect barFit =
        twinpad::sdk::fitPreservingAspect(kSrcWidth, kSrcHeight, kBarWidth, kBarHeight);
    expect(barFit.width == 12 && barFit.x == 6, "origen 4:3 en marco ancho deja barras laterales");
    std::vector<uint8_t> bars;
    twinpad::sdk::convertRgbaToPlanar(rgba.data(), kSrcWidth, kSrcHeight, kBarWidth, kBarHeight,
        barFit, false, 3, bars);
    // La columna 0 cae fuera del encuadre: luma de negro y croma neutro.
    expect(bars[0] == 16, "las barras laterales son negro de rango limitado (Y 16)");
    expect(bars[static_cast<size_t>(kBarWidth) * kBarHeight] == 128,
        "el croma de las barras es neutro (128)");
}

// TEST-0295 (CR-191): el cambio de resolución recrea el encoder, pero el
// timestamp de la AU no puede retroceder. El relay del Servidor y el
// decodificador del teléfono descartan toda AU con `ts_capture_us` no
// creciente, así que un ts que volvía a cero congelaba la imagen para el resto
// de la sesión en los cuatro hosts.
// TEST-0317 — verifies SPEC-006 §5 R2/§12: un peer que cerró no convierte el
// send del SDK en SIGPIPE (el proceso sigue vivo y send devuelve Error).
#ifndef _WIN32
volatile std::sig_atomic_t sSigPipeCount = 0;

extern "C" void countSigPipe(int) {
    sSigPipeCount = 1;
}
#endif

void test_send_does_not_raise_sigpipe() {
#ifndef _WIN32
    const int listener = ::socket(AF_INET, SOCK_STREAM, 0);
    expect(listener >= 0, "servidor loopback del test SIGPIPE");
    if (listener < 0) {
        return;
    }
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    address.sin_port = 0;
    const bool bound = ::bind(listener, reinterpret_cast<sockaddr*>(&address),
                         sizeof(address)) == 0;
    socklen_t length = sizeof(address);
    const bool named = bound && ::getsockname(listener,
                            reinterpret_cast<sockaddr*>(&address), &length) == 0;
    expect(named && ::listen(listener, 1) == 0, "listener efímero listo");
    if (!named) {
        ::close(listener);
        return;
    }

    twinpad::sdk::Socket socket;
    const bool connected = socket.connectLoopback(ntohs(address.sin_port));
    const int peer = connected ? ::accept(listener, nullptr, nullptr) : -1;
    expect(connected && peer >= 0, "socket del SDK conecta al listener");
    if (peer >= 0) {
        struct sigaction handler {};
        handler.sa_handler = countSigPipe;
        sigemptyset(&handler.sa_mask);
        struct sigaction previous {};
        sigaction(SIGPIPE, &handler, &previous);

        ::close(peer);
        ::close(listener);
        twinpad::sdk::IoStatus status = twinpad::sdk::IoStatus::Ok;
        size_t sent = 0;
        const char byte = 'x';
        for (int attempt = 0; attempt < 200 &&
             (status == twinpad::sdk::IoStatus::Ok ||
                 status == twinpad::sdk::IoStatus::WouldBlock);
             ++attempt) {
            status = socket.send(&byte, 1, sent);
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
        }
        expect(status == twinpad::sdk::IoStatus::Error,
            "send devuelve Error tras cerrar el peer");
        expect(sSigPipeCount == 0, "send no dispara SIGPIPE");
        sigaction(SIGPIPE, &previous, nullptr);
    } else {
        ::close(listener);
    }
#else
    expect(true, "SIGPIPE no existe en Windows");
#endif
}

void test_h264_encoder_timestamps_survive_resolution_change() {
    twinpad::sdk::H264Encoder encoder;
    encoder.setHardwareEnabled(false);
    twinpad::sdk::VideoConfig config;
    config.width = 64;
    config.height = 64;
    config.bitrateKbps = 4000;

    std::vector<uint8_t> rgba(64 * 64 * 4, 0x40);
    std::vector<uint8_t> annexB;
    uint64_t timestampUs = 0;
    bool idr = false;
    const bool first = encoder.encode(rgba.data(), 64, 64, config, true, annexB, timestampUs, idr);
    expect(first && timestampUs > 0, "el primer frame del encoder lleva timestamp");

    // Cambio de resolución (el drawer de la app): encoder nuevo, mismo wire.
    // La pausa de 20 ms da un ts esperado 20 ms mayor; si la época se reiniciara
    // al recrear el encoder, el nuevo ts volvería a casi cero (retroceso).
    constexpr uint64_t kSleepUs = 20'000;
    std::this_thread::sleep_for(std::chrono::microseconds(kSleepUs));
    std::vector<uint8_t> small(32 * 32 * 4, 0x80);
    config.width = 32;
    config.height = 32;
    std::vector<uint8_t> resized;
    uint64_t resizedTimestamp = 0;
    bool resizedIdr = false;
    const bool encoded = encoder.encode(small.data(), 32, 32, config, true, resized,
        resizedTimestamp, resizedIdr);
    expect(encoded, "tras el cambio de resolución se codifica el frame");
    expect(encoder.width() == 32 && encoder.height() == 32,
        "el encoder nuevo emite en el marco pedido");
    expect(resizedTimestamp >= timestampUs + kSleepUs / 2,
        "el timestamp sigue creciendo aunque el encoder se haya recreado (CR-191)");
    expect(resizedIdr, "la AU del encoder nuevo es IDR con SPS/PPS");
}

// CR-193: el teléfono envía el táctil normalizado sobre la imagen que recibe y
// esa imagen es el frame de emisión con sus barras (CR-179). Antes de entregarlo
// al adaptador se devuelve a la imagen del juego.
void test_touch_maps_back_to_content() {
    using twinpad::sdk::FitRect;
    using twinpad::sdk::touchToContent;

    // Nativo: sin barras no cambia nada, ni por redondeo.
    {
        uint32_t x = 12345;
        uint32_t y = 54321;
        touchToContent(1280, 720, FitRect{1280, 720, 0, 0}, x, y);
        expect(x == 12345 && y == 54321, "sin barras el táctil no se mueve");
    }

    // 4:3 en un marco 16:9: contenido 960x720 centrado y barras de 160 px.
    const FitRect fit{960, 720, 160, 0};
    {
        uint32_t x = 32768;
        uint32_t y = 32768;
        touchToContent(1280, 720, fit, x, y);
        expect(x == 32768 && y == 32768, "el centro sigue siendo el centro");
    }
    {
        uint32_t x = 0;
        uint32_t y = 0;
        touchToContent(1280, 720, fit, x, y);
        expect(x == 0 && y == 0, "un toque en la barra se pega al borde del contenido");
    }
    {
        uint32_t x = 65535;
        uint32_t y = 65535;
        touchToContent(1280, 720, fit, x, y);
        expect(x == 65535 && y == 65535, "la otra barra se pega al otro borde");
    }
    {
        // Borde izquierdo del contenido: 160 de 1280 columnas.
        uint32_t x = 8192;
        uint32_t y = 0;
        touchToContent(1280, 720, fit, x, y);
        expect(x == 0, "el borde del contenido vale 0");
    }
    {
        // Un cuarto del contenido: 240 px dentro de los 960 del marco.
        uint32_t x = static_cast<uint32_t>((160 + 240) * 65535 / 1280);
        uint32_t y = 0;
        touchToContent(1280, 720, fit, x, y);
        expect(x >= 16376 && x <= 16392, "el interior del contenido se reparte 0..65535");
    }

    // El encoder informa del encuadre que aplicó a ese frame.
    twinpad::sdk::H264Encoder encoder;
    encoder.setHardwareEnabled(false);
    twinpad::sdk::VideoConfig config;
    config.width = 1280;
    config.height = 720;
    config.bitrateKbps = 4000;
    std::vector<uint8_t> rgba(320 * 240 * 4, 0x20);
    std::vector<uint8_t> annexB;
    uint64_t timestampUs = 0;
    bool idr = false;
    expect(encoder.encode(rgba.data(), 320, 240, config, true, annexB, timestampUs, idr),
        "un panel 4:3 se codifica dentro de un marco 720p");
    const FitRect& last = encoder.lastFit();
    expect(last.width == 960 && last.height == 720 && last.x == 160 && last.y == 0,
        "el encoder informa del contenido 4:3 centrado (CR-193)");
}

// CR-184: canales genéricos de dispositivo (teclado, NFC y rumble) y la línea
// `video_stage_stats`. El SDK valida y serializa; el host adapta al formato de
// su emulador.
void test_device_channels() {
    expect(twinpad::sdk::BuildKeyboardRequestLine(false, "", 0) ==
            "{\"type\":\"keyboard_request\",\"on\":false}",
        "keyboard_request off sin campos extra");
    expect(twinpad::sdk::BuildKeyboardRequestLine(true, "hola", 24) ==
            "{\"type\":\"keyboard_request\",\"on\":true,\"text\":\"aG9sYQ\",\"max_length\":24}",
        "keyboard_request on con el texto en base64url y el techo");

    twinpad::sdk::KeyboardInput key;
    expect(twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"update\",\"text\":\"aG9sYQ\"}", key) &&
            key.action == twinpad::sdk::KeyboardAction::Update && key.textUtf8 == "hola",
        "keyboard_input update decodifica el texto UTF-8 del form");
    expect(twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"update\",\"text\":\"\"}", key) &&
            key.action == twinpad::sdk::KeyboardAction::Update && key.textUtf8.empty(),
        "keyboard_input update vacío borra el form");
    expect(twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"confirm\",\"text\":\"\"}", key) &&
            key.action == twinpad::sdk::KeyboardAction::Confirm,
        "keyboard_input confirm sin texto");
    expect(!twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"confirm\",\"text\":\"aG9sYQ\"}", key),
        "confirm con texto = línea inválida");
    expect(!twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"paste\",\"text\":\"\"}", key),
        "acción desconocida = línea inválida");
    expect(!twinpad::sdk::ParseKeyboardInput(
               "{\"type\":\"keyboard_input\",\"action\":\"update\"}", key),
        "keyboard_input sin text = línea inválida");

    // NFC: el wire lo llama `amiibo_tag`; el SDK entrega el dato crudo.
    std::vector<uint8_t> dump(540, 0x5A);
    const std::string encoded =
        twinpad::sdk::Base64UrlEncode(dump.data(), dump.size());
    const std::string tagLine = "{\"type\":\"amiibo_tag\",\"present\":true,"
        "\"uid\":\"0415aabbccddee\",\"data\":\"" + encoded + "\"}";
    twinpad::sdk::NfcTag tag;
    expect(twinpad::sdk::ParseNfcTag(tagLine, tag) && tag.present &&
            tag.uid == "0415aabbccddee" && tag.data[0] == 0x5A && tag.data[531] == 0x5A,
        "NFC presente con UID y volcado validados (532 B útiles)");
    expect(twinpad::sdk::ParseNfcTag(
               "{\"type\":\"amiibo_tag\",\"present\":false}", tag) && !tag.present,
        "NFC retirado sin uid ni data");
    expect(!twinpad::sdk::ParseNfcTag(
               "{\"type\":\"amiibo_tag\",\"present\":false,\"uid\":\"0415aabbccddee\"}", tag),
        "present:false con uid = línea inválida");
    expect(!twinpad::sdk::ParseNfcTag(
               "{\"type\":\"amiibo_tag\",\"present\":true,\"uid\":\"0415AABBCCDDEE\","
               "\"data\":\"" + encoded + "\"}", tag),
        "UID en mayúsculas = línea inválida");
    expect(!twinpad::sdk::ParseNfcTag(
               "{\"type\":\"amiibo_tag\",\"present\":true,\"uid\":\"0415aabbccddee\","
               "\"data\":\"" +
               twinpad::sdk::Base64UrlEncode(dump.data(), dump.size() - 1) + "\"}", tag),
        "volcado corto = línea inválida");
    expect(!twinpad::sdk::ParseNfcTag(tagLine.substr(0, tagLine.size() - 1) + ",\"x\":1}", tag),
        "campo desconocido en amiibo_tag = línea inválida");

    const uint8_t pattern[3] = {1, 2, 3};
    expect(twinpad::sdk::BuildRumbleLine(pattern, sizeof(pattern)) ==
            "{\"type\":\"rumble\",\"length\":3,\"data\":\"AQID\"}",
        "rumble con el patrón en base64url");
    expect(twinpad::sdk::BuildRumbleLine(nullptr, 0) ==
            "{\"type\":\"rumble\",\"length\":0,\"data\":\"\"}",
        "rumble de longitud 0 detiene la vibración");
    expect(twinpad::sdk::BuildRumbleLine(pattern, 121).empty(),
        "rumble de más de 120 bytes se rechaza");

    expect(twinpad::sdk::BuildStatsLine(5000, true, 1920, 1080, 1280, 720,
               "{\"stage\":\"scale\",\"count\":1,\"avg_us\":2,\"max_us\":3}", "") ==
            "{\"type\":\"video_stage_stats\",\"window_ms\":5000,\"hw\":true,"
            "\"in_w\":1920,\"in_h\":1080,\"out_w\":1280,\"out_h\":720,"
            "\"stages\":[{\"stage\":\"scale\",\"count\":1,\"avg_us\":2,\"max_us\":3}],"
            "\"events\":[]}",
        "video_stage_stats con los fragmentos del host");
}

}  // namespace

int main() {
    test_announce();
    test_input_report();
    test_mic();
    test_framing();
    test_frontier();
    test_media_channel();
    test_host_lines();
    test_device_channels();
    test_h264_encoder();
    test_send_does_not_raise_sigpipe();
    test_h264_encoder_timestamps_survive_resolution_change();
    test_frame_conversion_matches_reference();
    test_touch_maps_back_to_content();

    std::printf("%s\n", failures == 0 ? "OK. SDK de integración" : "FALLOS");
    return failures == 0 ? 0 : 1;
}
