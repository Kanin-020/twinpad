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
#define TWINPAD_CLIENT_MAX_PLAYERS 4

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
    int32_t stick_lx;             /* -127..127, X+ derecha */
    int32_t stick_ly;             /* -127..127, Y+ abajo */
    int32_t stick_rx;
    int32_t stick_ry;
    unsigned dpad;                /* 0..7 dirección, 8 = neutro */
    unsigned buttons;             /* máscara de 12 bits (bit 0 = A) */
    unsigned trigger_l2;          /* 0..255 */
    unsigned trigger_r2;          /* 0..255 */
    unsigned touch_x;             /* 0..65535 sobre la imagen publicada */
    unsigned touch_y;             /* 0..65535 */
    int touch_pressed;
    int has_motion;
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

/* Versión legible de la librería, p. ej. "client-sdk 0.1.0". */
TWINPAD_CLIENT_API const char* twinpad_client_version(void);

#ifdef __cplusplus
}
#endif

#endif /* TWINPAD_CLIENT_H */
