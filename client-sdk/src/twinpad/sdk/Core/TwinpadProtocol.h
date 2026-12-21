#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

// Contrato de wire del adaptador Twinpad (SPEC-006 §4/§7, SPEC-004 §4,
// SPEC-003 §4 del repo Twinpad). Este archivo NO conoce Twinpad SDK ni Aurora:
// solo std. Es la única pieza que sabe cómo se llaman los campos, para que el
// transporte, el cliente y los tests no los repitan por su cuenta.
//
// El servidor valida con `deny_unknown_fields` y rangos estrictos: cualquier
// desviación cierra el canal, así que el parseo de aquí es igual de estricto
// (campo desconocido, tipo equivocado o valor fuera de rango = línea inválida).

namespace twinpad::sdk {

// Puerto del canal primario del Servidor Twinpad en loopback (ADR-008). Lleva
// anuncio, frames y `input_report`; no hay QR ni selección de lado del juego.
// Sobreescribible al compilar para pruebas de host que no deben chocar con un
// servidor real en la máquina (misma idea que el hook E2E de Cemu): el default
// es siempre el del protocolo.
#ifndef TWINPAD_SDK_IPC_PORT
#define TWINPAD_SDK_IPC_PORT 8421
#endif
inline constexpr uint16_t kGameIpcPort = TWINPAD_SDK_IPC_PORT;

// Identidad anunciada (SPEC-006 §7). El SDK no la fija: cada adaptador pasa
// la suya. `game_id` debe cumplir [a-z0-9_.-] y 1..64 chars.
struct Announce {
    std::string_view gameId = "twinpad-game";
    std::string_view gameName = "Twinpad SDK";
    // Elementos de `capabilities` ya citados y separados por comas, p. ej.
    // `"second_screen","audio"`. Vacío = ninguna capability.
    std::string_view capabilities;
    // SPEC-006 §7 R12: el adaptador aplica el `input_report` al juego, así que
    // el Servidor no lo espeja en el mando virtual.
    bool inputConsumption = false;
};

// D-pad neutro de SPEC-004 §4 (0..7 = dirección, 8 = neutro).
inline constexpr uint8_t kDpadNeutral = 8;

// Bits canónicos de `buttons` (SPEC-004 §2: bit 0 = button_a).
enum ButtonBit : uint16_t {
    kButtonA = 1u << 0,
    kButtonB = 1u << 1,
    kButtonX = 1u << 2,
    kButtonY = 1u << 3,
    kButtonL1 = 1u << 4,
    kButtonR1 = 1u << 5,
    kButtonL3 = 1u << 6,
    kButtonR3 = 1u << 7,
    kButtonStart = 1u << 8,
    kButtonSelect = 1u << 9,
    kButtonExtra1 = 1u << 10,
    kButtonExtra2 = 1u << 11,
};

// Último `input_report` aceptado. `motion` no se consume en v1 (el giroscopio
// del teléfono no tiene consumidor en este port todavía): se valida su forma y
// se marca `hasMotion`, sin retener muestras.
constexpr uint8_t kMaxTwinpadPlayers = 10;

struct InputReport {
    // CR-174: jugador 1..4; el Servidor lo omite para el jugador 1.
    uint8_t player = 1;
    uint32_t seq = 0;
    int8_t stickLx = 0;
    int8_t stickLy = 0;
    int8_t stickRx = 0;
    int8_t stickRy = 0;
    uint8_t dpad = kDpadNeutral;
    uint16_t buttons = 0;
    uint8_t triggerL2 = 0;
    uint8_t triggerR2 = 0;
    uint16_t touchX = 0;
    uint16_t touchY = 0;
    bool touchPressed = false;
    // Inercia opcional (SPEC-004 §4): los tres campos del objeto `motion` o
    // ninguno. Sin `motion` válido el adaptador conserva la última muestra.
    bool hasMotion = false;
    uint64_t motionTimestampUs = 0;
    float accel[3] = {};  // m/s²
    float gyro[3] = {};   // rad/s
};

// Configuración de emisión vigente de la sesión (SPEC-003 §4, CR-027/CR-030/
// CR-074). `width`/`height` en 0/0 significan «dimensión nativa del panel»; el
// encoder escala a lo pedido antes de codificar. `bitrateKbps` ya viene
// clampeado al rango del contrato (1.000–30.000).
struct VideoConfig {
    uint32_t width = 0;
    uint32_t height = 0;
    int bitrateKbps = 8000;
};

// Línea de anuncio (§7 paso 1). `second_screen` porque este adaptador publica
// el panel; `input_consumption` porque aplica el gamepad del teléfono.
std::string BuildAnnounceLine(const Announce& announce);

// Línea `game_frame` con una access unit H.264 Annex B completa. `annexBBase64Url`
// ya viene codificado. `ts_capture_us` es monotónico y `idr` marca las unidades
// que llevan SPS/PPS (SPEC-003 §4): el servidor solo relaya H.264.
std::string BuildFrameLine(uint64_t gfn, uint16_t width, uint16_t height,
    uint64_t timestampUs, bool idr, std::string_view annexBBase64Url);

// El servidor pide un keyframe al entrar un cliente nuevo (DES-004 §7.4). El
// adaptador solo reconoce esta línea además de `input_report`.
bool IsForceIdrLine(std::string_view line);

// base64url sin padding: el mismo alfabeto y semántica que el resto del wire
// (SPEC-006 §7), para que el servidor no distinga quién lo emite.
std::string Base64UrlEncode(const uint8_t* data, size_t size);
// Decodificación estricta: rechaza la cadena entera ante un carácter inválido
// o un tamaño 4n+1 (misma semántica que el transporte de Cemu).
bool DecodeBase64Url(std::string_view text, std::vector<uint8_t>& out);

// Acumulador NDJSON: TCP no conserva límites de mensaje. `next` entrega una
// línea por llamada, sin el `\n` (y sin el `\r` de un peer que lo añada).
class LineBuffer {
public:
    void append(const char* data, size_t size);
    bool next(std::string& line);
    void clear();

private:
    std::string m_buffer;
};

// Parseo estricto de una línea `input_report` (sin `\n`). Devuelve false ante
// cualquier desviación: `type` distinto, campo desconocido o faltante, valor no
// entero o fuera de rango.
bool ParseInputReport(std::string_view line, InputReport& out);

// Parseo de una línea `video_config` (sin `\n`), la que el Servidor reenvía del
// drawer de la app (SPEC-003 §4). `type` es obligatorio; `w`/`h` van juntos (o
// no van) y `0/0` es el centinela de dimensión nativa. Los campos desconocidos
// se saltan a propósito: el Servidor puede añadir metadata (`fps` de apps
// antiguas, sin efecto desde CR-029). Devuelve false si la línea no configura
// nada o si un campo conocido tiene forma inválida.
bool ParseVideoConfig(std::string_view line, VideoConfig& out);

// Línea `mic_request` (SPEC-006 §4, CR-175): la demanda de micrófono del host.
std::string BuildMicRequestLine(bool on);

// Parseo estricto de una línea `mic_chunk` (sin `\n`): `samples` 32…32000 a
// 32 kHz y `data` base64url con exactamente el doble de bytes que muestras.
bool ParseMicChunk(std::string_view line, std::vector<int16_t>& out);

// ---- Canales genéricos de dispositivo (CR-184) ------------------------------

// Acción de un `keyboard_input` del wire (SPEC-006 §4, CR-044).
enum class KeyboardAction : int { Update = 1, Confirm = 2, Cancel = 3 };

struct KeyboardInput {
    KeyboardAction action = KeyboardAction::Update;
    std::string textUtf8;  // solo `update`; vacío borra el form (≤ 2048 B)
};

// Parseo estricto de `keyboard_input`: `action` conocida, `text` base64url
// UTF-8 solo con `update` (≤ 2048 B) y vacío exacto con `confirm`/`cancel`.
bool ParseKeyboardInput(std::string_view line, KeyboardInput& out);

// Línea `keyboard_request` canónica: `on` sin campos extra; con `on`, `text`
// en base64url UTF-8 y `max_length` 1…4096.
std::string BuildKeyboardRequestLine(bool on, std::string_view textUtf8, unsigned maxLength);

// Lectura NFC del teléfono (`amiibo_tag` en el wire, CR-126): `present` exacto;
// con `present`, UID NTAG215 de 14 hex minúscula y volcado de 540 B, del que se
// conservan los primeros 532 B que consume el HLE del host.
struct NfcTag {
    bool present = false;
    std::string uid;
    std::array<uint8_t, 532> data{};
};

bool ParseNfcTag(std::string_view line, NfcTag& out);

// Línea `rumble` (CR-033): `length` 0…120 y `data` base64url de exactamente
// `length` bytes; 0 = parar.
std::string BuildRumbleLine(const uint8_t* pattern, size_t length);

// Línea `video_stage_stats` (SPEC-002 R26, CR-053/CR-147): el host aporta sus
// fragmentos `stages`/`events` y la geometría; el SDK la serializa.
std::string BuildStatsLine(unsigned long windowMs, bool hardwareActive, unsigned inWidth,
    unsigned inHeight, unsigned outWidth, unsigned outHeight, std::string_view stagesJson,
    std::string_view eventsJson);

// ---- Canales de Cemu (SPEC-006 §7 R12, SPEC-005 R4/R8) ----------------------

// Servidor: audio del juego (8422) y media binario (8426). El canal primario
// (8421) sigue llevando anuncio, input y, como fallback, `game_frame`.
#ifndef TWINPAD_SDK_AUDIO_PORT
#define TWINPAD_SDK_AUDIO_PORT 8422
#endif
#ifndef TWINPAD_SDK_MEDIA_PORT
#define TWINPAD_SDK_MEDIA_PORT 8426
#endif
inline constexpr uint16_t kAudioIpcPort = TWINPAD_SDK_AUDIO_PORT;
inline constexpr uint16_t kMediaIpcPort = TWINPAD_SDK_MEDIA_PORT;

// Framing del canal media (CR-054): header LE de 32 bytes + access unit.
inline constexpr size_t kMediaFrameHeaderBytes = 32;
inline constexpr uint16_t kMediaFrameMagic = 0x5457;  // "TW"
inline constexpr uint8_t kMediaFrameFormatH264 = 1;

// Handshake de los canales extra. Sin listener, el SDK sigue por el canal
// primario (NDJSON) y no falla el anuncio.
std::string BuildMediaStartLine(std::string_view gameId);
std::string BuildAudioStartLine(std::string_view gameId, uint32_t rate, unsigned channels);
std::string BuildAudioStopLine(std::string_view gameId);
// `pcmBase64Url` ya viene codificado (s16 LE intercalado).
std::string BuildAudioChunkLine(std::string_view gameId, uint64_t seq, uint64_t timestampMs,
    std::string_view pcmBase64Url);

// Header little-endian del canal media: magic u16 | gfn u64 | ts u64 | idr u8 |
// w u16 | h u16 | len u32 | fmt u8 | reservado[4].
void BuildMediaFrameHeader(uint8_t* header, uint64_t gfn, uint64_t timestampUs, bool idr,
    uint16_t width, uint16_t height, uint32_t length);

// `input_reset` (CR-106): sesión de input nueva; el siguiente `input_report`
// abre la serie aunque su `seq` vuelva a empezar.
bool IsInputResetLine(std::string_view line);

}  // namespace twinpad::sdk
