// TEST-0291 — SDK de integración (CR-180): el anuncio se construye con la
// identidad del host y sus capabilities, el encuadre de CR-179 vive dentro de
// la librería y la frontera C rechaza lo que el contrato no admite.
//
// Se ejecuta suelto, sin Servidor ni emulador: cubre el wire y la fachada.

#include "twinpad_client.h"

#include "twinpad/sdk/Core/TwinpadProtocol.h"
#include "twinpad/sdk/Video/TwinpadScale.h"

#include <cstdio>
#include <cstring>
#include <string>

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

    const std::string alien = "{\"type\":\"input_report\",\"seq\":7,\"stick_lx\":0,"
                              "\"stick_ly\":0,\"stick_rx\":0,\"stick_ry\":0,\"dpad\":8,"
                              "\"buttons\":0,\"trigger_l2\":0,\"trigger_r2\":0,\"touch_x\":0,"
                              "\"touch_y\":0,\"touch_pressed\":false,\"turbo\":1}";
    expect(!twinpad::sdk::ParseInputReport(alien, report), "campo desconocido = línea inválida");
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
    expect(twinpad_client_publish_frame(client, nullptr, 4, 4) == 0, "frame nulo se rechaza");

    const uint8_t rgba[4 * 4 * 4] = {};
    expect(twinpad_client_publish_frame(client, rgba, 4, 4) == 0,
        "frame sin conexión no se acepta");

    twinpad_input input{};
    expect(twinpad_client_take_input(client, 0, &input) == 0, "jugador 0 está fuera de rango");
    expect(twinpad_client_take_input(client, TWINPAD_CLIENT_MAX_PLAYERS + 1, &input) == 0,
        "jugador fuera del máximo está fuera de rango");
    expect(twinpad_client_take_input(client, 1, &input) == 0, "sin reporte no hay snapshot");

    expect(twinpad_client_start(client) == 1, "start arranca el hilo");
    twinpad_client_stop(client);
    expect(twinpad_client_connected(client) == 0, "stop deja el cliente desconectado");
    twinpad_client_destroy(client);
    twinpad_client_destroy(nullptr);
    expect(true, "destroy acepta NULL");
}

}  // namespace

int main() {
    test_announce();
    test_input_report();
    test_framing();
    test_frontier();

    std::printf("%s\n", failures == 0 ? "OK. SDK de integración" : "FALLOS");
    return failures == 0 ? 0 : 1;
}
