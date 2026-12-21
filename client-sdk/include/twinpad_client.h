/*
 * Twinpad — SDK de integración (C ABI).
 *
 * Contrato único para todo host que hable con el Servidor Twinpad (SPEC-006 §4
 * y §7 del repo Twinpad). El wire, el transporte, el H.264 y el encuadre viven
 * dentro de la librería: el adaptador solo aporta de dónde sale el frame y a
 * dónde va el táctil.
 *
 * Reglas de la frontera (ADR-012):
 *  - C puro: sin STL, sin excepciones y sin tipos del emulador.
 *  - Las cadenas y buffers son del llamador; la librería no retiene punteros
 *    más allá de la llamada.
 *  - Ninguna función bloquea al hilo del juego: la red corre en su propio hilo.
 */
#ifndef TWINPAD_CLIENT_H
#define TWINPAD_CLIENT_H

#include <stddef.h>
#include <stdint.h>

#if defined(_WIN32)
#define TWINPAD_CLIENT_API __declspec(dllexport)
#else
#define TWINPAD_CLIENT_API __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* Versión del ABI de esta cabecera. Un host puede rechazar una librería con
 * versión mayor de la que conoce. */
#define TWINPAD_CLIENT_ABI 1

/* Jugadores que admite un mismo cliente (SPEC-006 §7 R16: el Servidor reparte
 * 1..10 por juego; cada adaptador soporta su propio subconjunto). */
#define TWINPAD_CLIENT_MAX_PLAYERS 10

/* Bits de `twinpad_input.buttons` (SPEC-004 §4). Los nombra el wire, no la
 * posición física: qué botón del mando es cada uno lo decide el adaptador. */
#define TWINPAD_BUTTON_A (1u << 0)
#define TWINPAD_BUTTON_B (1u << 1)
#define TWINPAD_BUTTON_X (1u << 2)
#define TWINPAD_BUTTON_Y (1u << 3)
#define TWINPAD_BUTTON_L1 (1u << 4)
#define TWINPAD_BUTTON_R1 (1u << 5)
#define TWINPAD_BUTTON_L3 (1u << 6)
#define TWINPAD_BUTTON_R3 (1u << 7)
#define TWINPAD_BUTTON_START (1u << 8)
#define TWINPAD_BUTTON_SELECT (1u << 9)
#define TWINPAD_BUTTON_EXTRA_1 (1u << 10)
#define TWINPAD_BUTTON_EXTRA_2 (1u << 11)

/* `dpad` neutro; 0..7 son las ocho direcciones (0 = N, 2 = E, 4 = S, 6 = O). */
#define TWINPAD_DPAD_NEUTRAL 8u

/* Identidad anunciada en `game_announce` (SPEC-006 §7). Los punteros solo se
 * leen durante `twinpad_client_create`. */
typedef struct twinpad_client_config {
    /* `game_id`: [a-z0-9_.-], 1..64 caracteres. Obligatorio. */
    const char* game_id;
    /* Nombre visible del host. Obligatorio. */
    const char* game_name;
    /* Elementos de `capabilities` ya citados y separados por comas, p. ej.
     * `"second_screen","audio"`. NULL o "" = ninguna. */
    const char* capabilities;
    /* 1 si el adaptador aplica el `input_report` al juego: el Servidor no lo
     * espeja en el mando virtual (SPEC-006 §7 R12). 0 en caso contrario. */
    int input_consumption;
    /* Puerto IPC del Servidor en loopback (ADR-008). 0 = el del protocolo
     * (8421). El test de host usa uno propio para no tocar un Servidor vivo. */
    unsigned ipc_port;
} twinpad_client_config;

/* Último `input_report` aceptado de un jugador (SPEC-004 §4). Todos los campos
 * van en la convención del wire, sin remapear: el adaptador decide su ABI. */
typedef struct twinpad_input {
    unsigned player;              /* 1..TWINPAD_CLIENT_MAX_PLAYERS */
    uint32_t seq;                 /* serie del wire, por jugador (SPEC-004 R2) */
    int32_t stick_lx;             /* -127..127, X+ derecha */
    int32_t stick_ly;             /* -127..127, Y+ abajo */
    int32_t stick_rx;
    int32_t stick_ry;
    unsigned dpad;                /* 0..7 dirección, 8 = neutro. Ojo: un struct
                                   * a cero vale 0, que es «norte»; hay que
                                   * poner TWINPAD_DPAD_NEUTRAL. */
    unsigned buttons;             /* máscara de 12 bits (bit 0 = A) */
    unsigned trigger_l2;          /* 0..255 */
    unsigned trigger_r2;          /* 0..255 */
    unsigned touch_x;             /* 0..65535 sobre la imagen del juego: las
                                   * barras del frame de emisión ya están
                                   * descontadas (CR-193) */
    unsigned touch_y;             /* 0..65535 */
    int touch_pressed;
    /* Inercia opcional (SPEC-004 §4). `has_motion` = 0 deja `accel`/`gyro` en
     * cero: el adaptador conserva su última muestra. */
    int has_motion;
    uint64_t motion_timestamp_us;
    float accel[3];               /* m/s² */
    float gyro[3];                /* rad/s */
} twinpad_input;

typedef struct twinpad_client twinpad_client;

/* Crea un cliente detenido. Devuelve NULL si `config` o sus cadenas no son
 * válidas. El cliente no abre el socket hasta `twinpad_client_start`. */
TWINPAD_CLIENT_API twinpad_client* twinpad_client_create(const twinpad_client_config* config);

/* Detiene y libera. Acepta NULL. */
TWINPAD_CLIENT_API void twinpad_client_destroy(twinpad_client* client);

/* Arranca el hilo de red (idempotente). El anuncio vive mientras la conexión
 * viva (SPEC-006 §6). */
TWINPAD_CLIENT_API int twinpad_client_start(twinpad_client* client);

/* Detiene el hilo y limpia el estado de entrada. Acepta NULL. */
TWINPAD_CLIENT_API void twinpad_client_stop(twinpad_client* client);

/* 1 mientras hay un Servidor conectado. */
TWINPAD_CLIENT_API int twinpad_client_connected(const twinpad_client* client);

/* Ofrece un cuadro RGBA8888 del panel (pitch = width*4). La librería encuadra
 * el contenido con su relación de aspecto antes de codificar (SPEC-003 §4.1,
 * CR-179). Devuelve 1 si el frame se aceptó y 0 si no hay conexión o el tamaño
 * no coincide. */
TWINPAD_CLIENT_API int twinpad_client_publish_frame(twinpad_client* client,
    const void* rgba, unsigned width, unsigned height);

/* Copia el último snapshot del jugador indicado. Devuelve 1 si existe, 0 si
 * aún no llegó o el jugador está fuera de rango (no toca `out`). */
TWINPAD_CLIENT_API int twinpad_client_take_input(const twinpad_client* client,
    unsigned player, twinpad_input* out);

/* CR-175: demanda de micrófono del host (`mic_request` en el wire). Cambiarla
 * descarta el PCM pendiente. Sin demanda, `twinpad_client_read_mic` devuelve 0. */
TWINPAD_CLIENT_API void twinpad_client_set_mic_demand(twinpad_client* client, int on);

/* Consume PCM s16 del micrófono del teléfono a `rate` Hz (0 = 32000). Devuelve
 * las muestras escritas (silencio si aún no llegó audio) o 0 sin demanda. */
TWINPAD_CLIENT_API unsigned twinpad_client_read_mic(twinpad_client* client,
    int16_t* samples, unsigned count, unsigned rate);

/* Muestras de 32 kHz pendientes en la cola del micrófono (0 sin demanda). El
 * host decide con este dato su colchón de jitter y cuándo hay audio fresco,
 * p. ej. para caer al micrófono local cuando el teléfono deja de enviar. */
TWINPAD_CLIENT_API unsigned long twinpad_client_mic_pending(const twinpad_client* client);

/* ---- Canales genéricos de dispositivo (CR-184) --------------------------- */

/* Acciones de `keyboard_input`. */
#define TWINPAD_KEYBOARD_UPDATE 1
#define TWINPAD_KEYBOARD_CONFIRM 2
#define TWINPAD_KEYBOARD_CANCEL 3

/* Demanda del teclado del juego (`keyboard_request`, CR-044). `text_utf8` es el
 * texto vigente del form y `max_length` 1…4096; el SDK lo serializa en base64url
 * y lo reenvía al reconectar. Con `on` = 0, `text_utf8` se ignora. */
TWINPAD_CLIENT_API void twinpad_client_set_keyboard_demand(twinpad_client* client, int on,
    const char* text_utf8, unsigned text_len, unsigned max_length);

typedef struct twinpad_keyboard_input {
    int action;               /* TWINPAD_KEYBOARD_UPDATE/CONFIRM/CANCEL */
    unsigned char text[2049]; /* UTF-8 del form; solo con `update` */
} twinpad_keyboard_input;

/* Siguiente `keyboard_input` (FIFO de 8, drop-old). Devuelve 1 si había uno. */
TWINPAD_CLIENT_API int twinpad_client_take_keyboard(twinpad_client* client,
    twinpad_keyboard_input* out);

/* Línea `keyboard_request` canónica, sin `\n`, copiada en `buffer` (con NUL).
 * Devuelve los bytes escritos sin el NUL, o 0 si no cabe. */
TWINPAD_CLIENT_API unsigned long twinpad_client_build_keyboard_request_line(int on,
    const char* text_utf8, unsigned text_len, unsigned max_length, char* buffer,
    unsigned long capacity);

/* Lectura NFC del teléfono (mensaje `amiibo_tag` del wire, CR-126). El SDK
 * valida el mensaje y entrega el dato crudo; el host lo adapta a su HLE. */
typedef struct twinpad_nfc_tag {
    int present;             /* 0 = tag retirado */
    char uid[15];            /* 14 hex minúscula del UID NTAG215 */
    unsigned char data[532]; /* primeros 532 B del volcado de 540 B */
} twinpad_nfc_tag;

/* Siguiente lectura NFC (FIFO de 8, drop-old). Devuelve 1 si había una. */
TWINPAD_CLIENT_API int twinpad_client_take_nfc(twinpad_client* client, twinpad_nfc_tag* out);

/* Vibración del juego (`rumble`, CR-033): `length` 0…120, 0 = parar. Devuelve 1
 * si se encoló, 0 sin conexión o con un patrón fuera de rango. */
TWINPAD_CLIENT_API int twinpad_client_publish_rumble(twinpad_client* client,
    const void* pattern, unsigned length);

/* Línea `video_stage_stats` (SPEC-002 R26): el host aporta sus fragmentos JSON
 * de etapas/eventos y su geometría; el SDK la serializa. Devuelve los bytes
 * escritos sin el NUL, o 0 si no cabe. */
TWINPAD_CLIENT_API unsigned long twinpad_client_build_stats_line(unsigned long window_ms,
    int hardware_active, unsigned in_w, unsigned in_h, unsigned out_w, unsigned out_h,
    const char* stages_json, const char* events_json, char* buffer, unsigned long capacity);

/* Canales de Cemu (SPEC-006 §7 R12): audio del juego hacia el canal 8422.
 * `samples_per_channel` en la tasa de la sesión (48 kHz); `channels` 1 o 2. El
 * bloque se intercala a estéreo s16 LE y el hilo de red lo trocea. Devuelve 0
 * sin conexión. */
TWINPAD_CLIENT_API int twinpad_client_publish_audio(twinpad_client* client,
    const int16_t* samples, unsigned long samples_per_channel, unsigned channels);

/* Envía una línea NDJSON suelta por el canal primario (por ejemplo
 * `camera_request`, `keyboard_request` o `mic_request`). El SDK añade el `\n`.
 * Devuelve 1 si se encoló, 0 sin conexión. */
TWINPAD_CLIENT_API int twinpad_client_send_line(twinpad_client* client, const char* line);

/* Siguiente línea que el SDK no consume (`camera_frame`, `keyboard_input`,
 * `amiibo_tag`, `mic_chunk`, `video_stage_stats`…), ya sin `\n`. Devuelve la
 * longitud copiada (0 si la cola está vacía o `capacity` no basta). */
TWINPAD_CLIENT_API unsigned long twinpad_client_take_line(twinpad_client* client,
    char* buffer, unsigned long capacity);

/* Pide un IDR en el siguiente frame codificado (CR-051). */
TWINPAD_CLIENT_API void twinpad_client_request_keyframe(twinpad_client* client);

/* Preferencia interna del backend por hardware (hosts/pruebas). Cemu no la
 * expone: allí el intento hardware es fijo (CR-186). Cambiarla recrea el encoder
 * en el siguiente frame; sin soporte se usa OpenH264. */
TWINPAD_CLIENT_API void twinpad_client_set_hardware_encoder(twinpad_client* client, int enabled);

/* 1 mientras el frame se codifica con el backend por hardware. */
TWINPAD_CLIENT_API int twinpad_client_hardware_encoder_active(const twinpad_client* client);

/* Frames publicados en la conexión vigente (diagnóstico del adaptador). */
TWINPAD_CLIENT_API uint64_t twinpad_client_frames_sent(const twinpad_client* client);

/* Telemetría del pipeline para el diagnóstico del host (opcional). */
typedef struct twinpad_client_stats {
    uint64_t published;      /* cuadros ofrecidos por la captura */
    uint64_t encoded;        /* cuadros codificados */
    uint64_t bytes;          /* bytes de access units enviados */
    uint64_t last_encode_us; /* duración del último encode */
} twinpad_client_stats;

TWINPAD_CLIENT_API void twinpad_client_get_stats(const twinpad_client* client,
    twinpad_client_stats* out);

/* Versión legible de la librería, p. ej. "client-sdk 0.1.0". */
TWINPAD_CLIENT_API const char* twinpad_client_version(void);

#ifdef __cplusplus
}
#endif

#endif /* TWINPAD_CLIENT_H */
