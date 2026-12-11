// Implementación del contrato C de `include/twinpad_client.h` sobre el cliente
// C++ del wire. Es la única traducción entre la frontera C y las clases del
// SDK: todo lo demás (protocolo, socket, H.264, encuadre) queda dentro.

#include "twinpad_client.h"

#include "twinpad/sdk/Client/TwinpadClient.h"
#include "twinpad/sdk/Core/TwinpadProtocol.h"

#include <cstring>
#include <memory>
#include <string>
#include <utility>
#include <vector>

struct twinpad_client {
    twinpad::sdk::Client impl;
    std::string version;
};

namespace {

bool validGameId(const char* value) {
    if (value == nullptr)
        return false;
    const size_t length = std::strlen(value);
    if (length == 0 || length > 64)
        return false;
    for (size_t index = 0; index < length; ++index) {
        const char c = value[index];
        const bool ok = (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '_' || c == '.' ||
            c == '-';
        if (!ok)
            return false;
    }
    return true;
}

bool validGameName(const char* value) {
    if (value == nullptr)
        return false;
    const size_t length = std::strlen(value);
    return length > 0 && length <= 128;
}

}  // namespace

extern "C" {

twinpad_client* twinpad_client_create(const twinpad_client_config* config) {
    if (config == nullptr || !validGameId(config->game_id) || !validGameName(config->game_name))
        return nullptr;

    twinpad::sdk::Announce announce;
    announce.gameId = config->game_id;
    announce.gameName = config->game_name;
    announce.capabilities = config->capabilities != nullptr ? config->capabilities : "";
    announce.inputConsumption = config->input_consumption != 0;

    if (config->ipc_port > 65535u)
        return nullptr;
    const auto port = static_cast<uint16_t>(config->ipc_port);

    auto* client = new twinpad_client{twinpad::sdk::Client{std::move(announce), port},
        std::string{"client-sdk 0.1.0"}};
    return client;
}

void twinpad_client_destroy(twinpad_client* client) {
    if (client == nullptr)
        return;
    client->impl.stop();
    delete client;
}

int twinpad_client_start(twinpad_client* client) {
    if (client == nullptr)
        return 0;
    client->impl.start();
    return 1;
}

void twinpad_client_stop(twinpad_client* client) {
    if (client == nullptr)
        return;
    client->impl.stop();
}

int twinpad_client_connected(const twinpad_client* client) {
    if (client == nullptr)
        return 0;
    return client->impl.connected() ? 1 : 0;
}

int twinpad_client_publish_frame(twinpad_client* client, const void* rgba, unsigned width,
    unsigned height) {
    if (client == nullptr || rgba == nullptr || width == 0 || height == 0)
        return 0;
    const auto* bytes = static_cast<const uint8_t*>(rgba);
    const size_t size = static_cast<size_t>(width) * height * 4u;
    std::vector<uint8_t> copy(bytes, bytes + size);
    return client->impl.publishFrame(std::move(copy), width, height) ? 1 : 0;
}

int twinpad_client_take_input(const twinpad_client* client, unsigned player,
    twinpad_input* out) {
    if (client == nullptr || out == nullptr || player < 1 ||
        player > TWINPAD_CLIENT_MAX_PLAYERS)
        return 0;

    twinpad::sdk::InputReport report;
    if (!client->impl.takeInput(static_cast<uint8_t>(player), report))
        return 0;

    twinpad_input input{};
    input.player = report.player;
    input.seq = report.seq;
    input.stick_lx = report.stickLx;
    input.stick_ly = report.stickLy;
    input.stick_rx = report.stickRx;
    input.stick_ry = report.stickRy;
    input.dpad = report.dpad;
    input.buttons = report.buttons;
    input.trigger_l2 = report.triggerL2;
    input.trigger_r2 = report.triggerR2;
    input.touch_x = report.touchX;
    input.touch_y = report.touchY;
    input.touch_pressed = report.touchPressed ? 1 : 0;
    input.has_motion = report.hasMotion ? 1 : 0;
    input.motion_timestamp_us = report.motionTimestampUs;
    for (int axis = 0; axis < 3; ++axis) {
        input.accel[axis] = report.accel[axis];
        input.gyro[axis] = report.gyro[axis];
    }
    *out = input;
    return 1;
}

void twinpad_client_set_mic_demand(twinpad_client* client, int on) {
    if (client == nullptr)
        return;
    client->impl.setMicDemand(on != 0);
}

unsigned long twinpad_client_mic_pending(const twinpad_client* client) {
    if (client == nullptr) {
        return 0;
    }
    return static_cast<unsigned long>(client->impl.micPending());
}

unsigned twinpad_client_read_mic(twinpad_client* client, int16_t* samples, unsigned count,
    unsigned rate) {
    if (client == nullptr || samples == nullptr || count == 0)
        return 0;
    return static_cast<unsigned>(client->impl.readMic(samples, count, rate));
}

int twinpad_client_publish_audio(twinpad_client* client, const int16_t* samples,
    unsigned long samples_per_channel, unsigned channels) {
    if (client == nullptr)
        return 0;
    return client->impl.publishAudio(samples, samples_per_channel, channels) ? 1 : 0;
}

int twinpad_client_send_line(twinpad_client* client, const char* line) {
    if (client == nullptr || line == nullptr)
        return 0;
    const size_t length = std::strlen(line);
    if (length == 0 || length > 64 * 1024)
        return 0;
    return client->impl.sendLine(std::string(line, length)) ? 1 : 0;
}

unsigned long twinpad_client_take_line(twinpad_client* client, char* buffer,
    unsigned long capacity) {
    if (client == nullptr)
        return 0;
    std::string line;
    if (!client->impl.takeLine(line))
        return 0;
    if (buffer == nullptr || capacity <= line.size())
        return 0;
    std::memcpy(buffer, line.data(), line.size());
    buffer[line.size()] = '\0';
    return static_cast<unsigned long>(line.size());
}

void twinpad_client_request_keyframe(twinpad_client* client) {
    if (client == nullptr)
        return;
    client->impl.requestKeyframe();
}

void twinpad_client_set_hardware_encoder(twinpad_client* client, int enabled) {
    if (client == nullptr)
        return;
    client->impl.setHardwareEncoder(enabled != 0);
}

int twinpad_client_hardware_encoder_active(const twinpad_client* client) {
    if (client == nullptr)
        return 0;
    return client->impl.hardwareEncoderActive() ? 1 : 0;
}

uint64_t twinpad_client_frames_sent(const twinpad_client* client) {
    if (client == nullptr)
        return 0;
    return client->impl.framesSent();
}

void twinpad_client_get_stats(const twinpad_client* client, twinpad_client_stats* out) {
    if (out == nullptr)
        return;
    twinpad_client_stats stats{};
    if (client != nullptr) {
        const twinpad::sdk::Client::Stats impl = client->impl.stats();
        stats.published = impl.published;
        stats.encoded = impl.encoded;
        stats.bytes = impl.bytes;
        stats.last_encode_us = impl.lastEncodeUs;
    }
    *out = stats;
}

const char* twinpad_client_version(void) {
    return "client-sdk 0.1.0";
}

}  // extern "C"
