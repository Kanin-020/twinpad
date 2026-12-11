#include "twinpad/sdk/Core/TwinpadProtocol.h"

#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <limits>

namespace twinpad::sdk {
namespace {

constexpr char kBase64Alphabet[] =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

int decodeSymbol(char symbol) {
    if (symbol >= 'A' && symbol <= 'Z') {
        return symbol - 'A';
    }
    if (symbol >= 'a' && symbol <= 'z') {
        return symbol - 'a' + 26;
    }
    if (symbol >= '0' && symbol <= '9') {
        return symbol - '0' + 52;
    }
    if (symbol == '-') {
        return 62;
    }
    if (symbol == '_') {
        return 63;
    }
    return -1;
}

// Lector JSON mínimo y estricto: los mensajes del wire son objetos planos de
// números y booleanos (más `motion`, que se salta entero). No se usa un parser
// genérico a propósito — así el conjunto de campos aceptados es exactamente el
// de SPEC-004 §4 y no se cuela nada.
class Scanner {
public:
    explicit Scanner(std::string_view text) : mText(text) {}

    void skipSpace() {
        while (mPos < mText.size()) {
            const char c = mText[mPos];
            if (c != ' ' && c != '\t' && c != '\n' && c != '\r') {
                break;
            }
            ++mPos;
        }
    }

    bool atEnd() {
        skipSpace();
        return mPos >= mText.size();
    }

    bool accept(char expected) {
        skipSpace();
        if (mPos >= mText.size() || mText[mPos] != expected) {
            return false;
        }
        ++mPos;
        return true;
    }

    bool parseString(std::string& out) {
        if (!accept('"')) {
            return false;
        }
        out.clear();
        while (mPos < mText.size()) {
            const char c = mText[mPos++];
            if (c == '"') {
                return true;
            }
            if (c != '\\') {
                out.push_back(c);
                continue;
            }
            if (mPos >= mText.size()) {
                return false;
            }
            const char escaped = mText[mPos++];
            switch (escaped) {
            case '"': out.push_back('"'); break;
            case '\\': out.push_back('\\'); break;
            case '/': out.push_back('/'); break;
            case 'b': out.push_back('\b'); break;
            case 'f': out.push_back('\f'); break;
            case 'n': out.push_back('\n'); break;
            case 'r': out.push_back('\r'); break;
            case 't': out.push_back('\t'); break;
            case 'u': {
                if (mPos + 4 > mText.size()) {
                    return false;
                }
                unsigned value = 0;
                for (int index = 0; index < 4; ++index) {
                    const char digit = mText[mPos++];
                    value <<= 4;
                    if (digit >= '0' && digit <= '9') {
                        value |= static_cast<unsigned>(digit - '0');
                    } else if (digit >= 'a' && digit <= 'f') {
                        value |= static_cast<unsigned>(digit - 'a' + 10);
                    } else if (digit >= 'A' && digit <= 'F') {
                        value |= static_cast<unsigned>(digit - 'A' + 10);
                    } else {
                        return false;
                    }
                }
                // Las claves y valores del wire son ASCII; un escape mayor se
                // acepta en forma pero no se reconstruye (no hay campo que lo use).
                if (value < 0x80) {
                    out.push_back(static_cast<char>(value));
                }
                break;
            }
            default: return false;
            }
        }
        return false;
    }

    bool parseInteger(long long& out) {
        skipSpace();
        const size_t start = mPos;
        if (mPos < mText.size() && (mText[mPos] == '-' || mText[mPos] == '+')) {
            ++mPos;
        }
        const size_t digits = mPos;
        while (mPos < mText.size() && mText[mPos] >= '0' && mText[mPos] <= '9') {
            ++mPos;
        }
        if (mPos == digits || mPos - start > 20) {
            return false;
        }
        // Un entero del wire nunca continúa con fracción ni exponente; dejarlo
        // pasar convertiría "seq": 1.5 en un reporte válido por redondeo.
        if (mPos < mText.size()) {
            const char c = mText[mPos];
            if (c == '.' || c == 'e' || c == 'E') {
                return false;
            }
        }
        const std::string token(mText.substr(start, mPos - start));
        out = std::strtoll(token.c_str(), nullptr, 10);
        return true;
    }

    // Número con fracción/exponente (solo dentro de `motion`). Se acepta la
    // forma completa de JSON y se exige un dígito donde toca, para que
    // "0." o "1e" no pasen como cero.
    bool parseFloat(double& out) {
        skipSpace();
        const size_t start = mPos;
        if (mPos < mText.size() && mText[mPos] == '-') {
            ++mPos;
        }
        const size_t integerDigits = mPos;
        while (mPos < mText.size() && mText[mPos] >= '0' && mText[mPos] <= '9') {
            ++mPos;
        }
        if (mPos == integerDigits) {
            return false;
        }
        if (mPos < mText.size() && mText[mPos] == '.') {
            ++mPos;
            const size_t fractionDigits = mPos;
            while (mPos < mText.size() && mText[mPos] >= '0' && mText[mPos] <= '9') {
                ++mPos;
            }
            if (mPos == fractionDigits) {
                return false;
            }
        }
        if (mPos < mText.size() && (mText[mPos] == 'e' || mText[mPos] == 'E')) {
            ++mPos;
            if (mPos < mText.size() && (mText[mPos] == '+' || mText[mPos] == '-')) {
                ++mPos;
            }
            const size_t exponentDigits = mPos;
            while (mPos < mText.size() && mText[mPos] >= '0' && mText[mPos] <= '9') {
                ++mPos;
            }
            if (mPos == exponentDigits) {
                return false;
            }
        }
        const std::string token(mText.substr(start, mPos - start));
        out = std::strtod(token.c_str(), nullptr);
        return std::isfinite(out);
    }

    bool parseBool(bool& out) {
        skipSpace();
        if (mText.compare(mPos, 4, "true") == 0) {
            mPos += 4;
            out = true;
            return true;
        }
        if (mText.compare(mPos, 5, "false") == 0) {
            mPos += 5;
            out = false;
            return true;
        }
        return false;
    }

    bool skipValue(int depth) {
        if (depth > 8) {
            return false;
        }
        skipSpace();
        if (mPos >= mText.size()) {
            return false;
        }
        const char c = mText[mPos];
        if (c == '{') {
            ++mPos;
            if (accept('}')) {
                return true;
            }
            for (;;) {
                std::string key;
                if (!parseString(key) || !accept(':')) {
                    return false;
                }
                if (!skipValue(depth + 1)) {
                    return false;
                }
                if (accept('}')) {
                    return true;
                }
                if (!accept(',')) {
                    return false;
                }
            }
        }
        if (c == '[') {
            ++mPos;
            if (accept(']')) {
                return true;
            }
            for (;;) {
                if (!skipValue(depth + 1)) {
                    return false;
                }
                if (accept(']')) {
                    return true;
                }
                if (!accept(',')) {
                    return false;
                }
            }
        }
        if (c == '"') {
            std::string ignored;
            return parseString(ignored);
        }
        if (c == 't' || c == 'f') {
            bool ignored = false;
            return parseBool(ignored);
        }
        if (mText.compare(mPos, 4, "null") == 0) {
            mPos += 4;
            return true;
        }
        long long integer = 0;
        if (parseInteger(integer)) {
            return true;
        }
        // Números no enteros (solo aparecen dentro de `motion`): token libre.
        const size_t start = mPos;
        while (mPos < mText.size()) {
            const char n = mText[mPos];
            if ((n >= '0' && n <= '9') || n == '-' || n == '+' || n == '.' || n == 'e' ||
                n == 'E') {
                ++mPos;
            } else {
                break;
            }
        }
        return mPos > start;
    }

private:
    std::string_view mText;
    size_t mPos = 0;
};

bool readInteger(Scanner& scanner, long long low, long long high, long long& out) {
    long long value = 0;
    if (!scanner.parseInteger(value)) {
        return false;
    }
    if (value < low || value > high) {
        return false;
    }
    out = value;
    return true;
}

}  // namespace

std::string BuildAnnounceLine(const Announce& announce) {
    std::string line = "{\"type\":\"game_announce\",\"game_id\":\"" +
        std::string(announce.gameId) + "\",\"game_name\":\"" +
        std::string(announce.gameName) + "\",\"capabilities\":[";
    std::string capabilities(announce.capabilities);
    if (announce.inputConsumption) {
        if (!capabilities.empty())
            capabilities += ',';
        capabilities += "\"input_consumption\"";
    }
    line += capabilities;
    line += "]}";
    return line;
}

std::string BuildFrameLine(uint64_t gfn, uint16_t width, uint16_t height,
    uint64_t timestampUs, bool idr, std::string_view annexBBase64Url) {
    std::string line;
    line.reserve(annexBBase64Url.size() + 128);
    line += "{\"type\":\"game_frame\",\"gfn\":";
    line += std::to_string(gfn);
    line += ",\"w\":";
    line += std::to_string(width);
    line += ",\"h\":";
    line += std::to_string(height);
    line += ",\"fmt\":\"h264\",\"ts_capture_us\":";
    line += std::to_string(timestampUs);
    line += idr ? ",\"idr\":true,\"data\":\"" : ",\"idr\":false,\"data\":\"";
    line += annexBBase64Url;
    line += "\"}";
    return line;
}

bool IsForceIdrLine(std::string_view line) {
    // El servidor emite esta línea en su forma canónica y sin campos extra.
    return line == "{\"type\":\"video_force_idr\"}";
}

std::string Base64UrlEncode(const uint8_t* data, size_t size) {
    std::string out;
    out.reserve((size + 2) / 3 * 4);
    size_t index = 0;
    while (index + 3 <= size) {
        const uint32_t chunk = (static_cast<uint32_t>(data[index]) << 16) |
            (static_cast<uint32_t>(data[index + 1]) << 8) |
            static_cast<uint32_t>(data[index + 2]);
        out.push_back(kBase64Alphabet[(chunk >> 18) & 0x3F]);
        out.push_back(kBase64Alphabet[(chunk >> 12) & 0x3F]);
        out.push_back(kBase64Alphabet[(chunk >> 6) & 0x3F]);
        out.push_back(kBase64Alphabet[chunk & 0x3F]);
        index += 3;
    }
    const size_t remaining = size - index;
    if (remaining == 1) {
        const uint32_t chunk = static_cast<uint32_t>(data[index]) << 16;
        out.push_back(kBase64Alphabet[(chunk >> 18) & 0x3F]);
        out.push_back(kBase64Alphabet[(chunk >> 12) & 0x3F]);
    } else if (remaining == 2) {
        const uint32_t chunk = (static_cast<uint32_t>(data[index]) << 16) |
            (static_cast<uint32_t>(data[index + 1]) << 8);
        out.push_back(kBase64Alphabet[(chunk >> 18) & 0x3F]);
        out.push_back(kBase64Alphabet[(chunk >> 12) & 0x3F]);
        out.push_back(kBase64Alphabet[(chunk >> 6) & 0x3F]);
    }
    return out;
}

bool DecodeBase64Url(std::string_view text, std::vector<uint8_t>& out) {
    out.clear();
    if (text.size() % 4 == 1) {
        return false;
    }
    uint32_t accumulator = 0;
    int bits = 0;
    for (const char symbol : text) {
        const int value = decodeSymbol(symbol);
        if (value < 0) {
            return false;
        }
        accumulator = (accumulator << 6) | static_cast<uint32_t>(value);
        bits += 6;
        if (bits >= 8) {
            bits -= 8;
            out.push_back(static_cast<uint8_t>((accumulator >> bits) & 0xFF));
        }
    }
    return true;
}

void LineBuffer::append(const char* data, size_t size) {
    m_buffer.append(data, size);
}

bool LineBuffer::next(std::string& line) {
    const size_t newline = m_buffer.find('\n');
    if (newline == std::string::npos) {
        return false;
    }
    line.assign(m_buffer, 0, newline);
    if (!line.empty() && line.back() == '\r') {
        line.pop_back();
    }
    m_buffer.erase(0, newline + 1);
    return true;
}

void LineBuffer::clear() {
    m_buffer.clear();
}

bool ParseInputReport(std::string_view line, InputReport& out) {
    Scanner scanner(line);
    if (!scanner.accept('{')) {
        return false;
    }

    InputReport report;
    bool haveType = false;
    bool haveSeq = false;
    bool haveStickLx = false;
    bool haveStickLy = false;
    bool haveStickRx = false;
    bool haveStickRy = false;
    bool haveDpad = false;
    bool haveButtons = false;
    bool haveTriggerL2 = false;
    bool haveTriggerR2 = false;
    bool haveTouchX = false;
    bool haveTouchY = false;
    bool haveTouchPressed = false;

    bool first = true;
    for (;;) {
        if (scanner.accept('}')) {
            break;
        }
        if (!first && !scanner.accept(',')) {
            return false;
        }
        first = false;

        std::string key;
        if (!scanner.parseString(key) || !scanner.accept(':')) {
            return false;
        }

        long long integer = 0;
        if (key == "type") {
            std::string type;
            if (!scanner.parseString(type) || type != "input_report") {
                return false;
            }
            haveType = true;
        } else if (key == "player") {
            // CR-174: opcional, 1-based; ausente equivale al jugador 1.
            // El wire admite 1..10; Twinpad SDK solo aplica 1..4.
            if (!readInteger(scanner, 1, 10, integer)) {
                return false;
            }
            report.player = static_cast<uint8_t>(integer);
        } else if (key == "seq") {
            if (!readInteger(scanner, 0, 4294967295LL, integer)) {
                return false;
            }
            report.seq = static_cast<uint32_t>(integer);
            haveSeq = true;
        } else if (key == "stick_lx") {
            if (!readInteger(scanner, -127, 127, integer)) {
                return false;
            }
            report.stickLx = static_cast<int8_t>(integer);
            haveStickLx = true;
        } else if (key == "stick_ly") {
            if (!readInteger(scanner, -127, 127, integer)) {
                return false;
            }
            report.stickLy = static_cast<int8_t>(integer);
            haveStickLy = true;
        } else if (key == "stick_rx") {
            if (!readInteger(scanner, -127, 127, integer)) {
                return false;
            }
            report.stickRx = static_cast<int8_t>(integer);
            haveStickRx = true;
        } else if (key == "stick_ry") {
            if (!readInteger(scanner, -127, 127, integer)) {
                return false;
            }
            report.stickRy = static_cast<int8_t>(integer);
            haveStickRy = true;
        } else if (key == "dpad") {
            if (!readInteger(scanner, 0, kDpadNeutral, integer)) {
                return false;
            }
            report.dpad = static_cast<uint8_t>(integer);
            haveDpad = true;
        } else if (key == "buttons") {
            if (!readInteger(scanner, 0, 65535, integer)) {
                return false;
            }
            report.buttons = static_cast<uint16_t>(integer);
            haveButtons = true;
        } else if (key == "trigger_l2") {
            if (!readInteger(scanner, 0, 255, integer)) {
                return false;
            }
            report.triggerL2 = static_cast<uint8_t>(integer);
            haveTriggerL2 = true;
        } else if (key == "trigger_r2") {
            if (!readInteger(scanner, 0, 255, integer)) {
                return false;
            }
            report.triggerR2 = static_cast<uint8_t>(integer);
            haveTriggerR2 = true;
        } else if (key == "touch_x") {
            if (!readInteger(scanner, 0, 65535, integer)) {
                return false;
            }
            report.touchX = static_cast<uint16_t>(integer);
            haveTouchX = true;
        } else if (key == "touch_y") {
            if (!readInteger(scanner, 0, 65535, integer)) {
                return false;
            }
            report.touchY = static_cast<uint16_t>(integer);
            haveTouchY = true;
        } else if (key == "touch_pressed") {
            bool pressed = false;
            if (!scanner.parseBool(pressed)) {
                return false;
            }
            report.touchPressed = pressed;
            haveTouchPressed = true;
        } else if (key == "motion") {
            // Snapshot inercial estricto (SPEC-004 §4): los tres campos, sin extras.
            if (!scanner.accept('{')) {
                return false;
            }
            bool haveTimestamp = false;
            bool haveAccel = false;
            bool haveGyro = false;
            if (!scanner.accept('}')) {
                for (;;) {
                    std::string motionKey;
                    if (!scanner.parseString(motionKey) || !scanner.accept(':')) {
                        return false;
                    }
                    if (motionKey == "timestamp_us") {
                        if (!readInteger(scanner, 0, std::numeric_limits<long long>::max(),
                                integer)) {
                            return false;
                        }
                        report.motionTimestampUs = static_cast<uint64_t>(integer);
                        haveTimestamp = true;
                    } else if (motionKey == "accel" || motionKey == "gyro") {
                        float* axis = motionKey == "accel" ? report.accel : report.gyro;
                        if (!scanner.accept('[')) {
                            return false;
                        }
                        for (int index = 0; index < 3; ++index) {
                            if (index != 0 && !scanner.accept(',')) {
                                return false;
                            }
                            double number = 0.0;
                            if (!scanner.parseFloat(number) ||
                                !std::isfinite(static_cast<float>(number))) {
                                return false;
                            }
                            axis[index] = static_cast<float>(number);
                        }
                        if (!scanner.accept(']')) {
                            return false;
                        }
                        (motionKey == "accel" ? haveAccel : haveGyro) = true;
                    } else {
                        return false;
                    }
                    if (scanner.accept('}')) {
                        break;
                    }
                    if (!scanner.accept(',')) {
                        return false;
                    }
                }
            }
            if (!haveTimestamp || !haveAccel || !haveGyro) {
                return false;
            }
            report.hasMotion = true;
        } else {
            // deny_unknown_fields: el servidor cerraría el canal por esto.
            return false;
        }
    }

    if (!scanner.atEnd()) {
        return false;
    }
    if (!haveType || !haveSeq || !haveStickLx || !haveStickLy || !haveStickRx || !haveStickRy ||
        !haveDpad || !haveButtons || !haveTriggerL2 || !haveTriggerR2 || !haveTouchX ||
        !haveTouchY || !haveTouchPressed) {
        return false;
    }

    out = report;
    return true;
}

bool ParseVideoConfig(std::string_view line, VideoConfig& out) {
    Scanner scanner(line);
    VideoConfig config;
    bool haveType = false;
    bool haveWidth = false;
    bool haveHeight = false;
    bool haveAnyValue = false;

    if (!scanner.accept('{') || scanner.accept('}')) {
        return false;
    }
    for (;;) {
        std::string key;
        if (!scanner.parseString(key) || !scanner.accept(':')) {
            return false;
        }
        if (key == "type") {
            std::string type;
            if (!scanner.parseString(type) || type != "video_config" || haveType) {
                return false;
            }
            haveType = true;
        } else if (key == "bitrate_kbps") {
            long long integer = 0;
            if (!scanner.parseInteger(integer) || integer < 0) {
                return false;
            }
            // Mismo clamp que el Servidor y Cemu (SPEC-003 §4): 1.000–30.000.
            config.bitrateKbps = static_cast<int>(std::clamp<long long>(integer, 1000, 30000));
            haveAnyValue = true;
        } else if (key == "w") {
            long long integer = 0;
            if (!scanner.parseInteger(integer) || integer < 0 || integer > 3840) {
                return false;
            }
            config.width = static_cast<uint32_t>(integer);
            haveWidth = true;
            haveAnyValue = true;
        } else if (key == "h") {
            long long integer = 0;
            if (!scanner.parseInteger(integer) || integer < 0 || integer > 2160) {
                return false;
            }
            config.height = static_cast<uint32_t>(integer);
            haveHeight = true;
            haveAnyValue = true;
        } else if (!scanner.skipValue(0)) {
            // Campo ajeno (p. ej. `fps` de una app anterior a CR-029).
            return false;
        }
        if (scanner.accept('}')) {
            break;
        }
        if (!scanner.accept(',')) {
            return false;
        }
    }

    if (!scanner.atEnd() || !haveType || !haveAnyValue) {
        return false;
    }
    // `w` y `h` viajan juntos; `0/0` es el centinela de nativo (CR-074).
    if (haveWidth != haveHeight) {
        return false;
    }
    if (haveWidth) {
        const bool nativeWidth = config.width == 0;
        const bool nativeHeight = config.height == 0;
        if (nativeWidth != nativeHeight) {
            return false;
        }
        if (!nativeWidth) {
            // Dimensiones pares: I420 no tiene muestreo para impares.
            config.width = std::clamp<uint32_t>(config.width, 16, 3840) & ~1u;
            config.height = std::clamp<uint32_t>(config.height, 16, 2160) & ~1u;
        }
    }

    out = config;
    return true;
}

std::string BuildMicRequestLine(bool on) {
    return on ? "{\"type\":\"mic_request\",\"on\":true}"
              : "{\"type\":\"mic_request\",\"on\":false}";
}

bool ParseMicChunk(std::string_view line, std::vector<int16_t>& out) {
    Scanner scanner(line);
    if (!scanner.accept('{')) {
        return false;
    }

    bool haveType = false;
    bool haveSamples = false;
    bool haveData = false;
    long long samples = 0;
    std::vector<uint8_t> bytes;

    bool first = true;
    for (;;) {
        if (scanner.accept('}')) {
            break;
        }
        if (!first && !scanner.accept(',')) {
            return false;
        }
        first = false;

        std::string key;
        if (!scanner.parseString(key) || !scanner.accept(':')) {
            return false;
        }
        if (key == "type") {
            std::string type;
            if (!scanner.parseString(type) || type != "mic_chunk" || haveType) {
                return false;
            }
            haveType = true;
        } else if (key == "samples") {
            if (!readInteger(scanner, 32, 32000, samples) || haveSamples) {
                return false;
            }
            haveSamples = true;
        } else if (key == "data") {
            std::string encoded;
            // 32000 muestras s16 = 64000 bytes; su base64url no puede superar
            // este tamaño. Se rechaza antes de decodificar para no reservar de más.
            if (haveData || !scanner.parseString(encoded) || encoded.size() > 85336 ||
                !DecodeBase64Url(encoded, bytes)) {
                return false;
            }
            haveData = true;
        } else {
            // deny_unknown_fields: el Servidor cerraría el canal por esto.
            return false;
        }
    }

    if (!scanner.atEnd() || !haveType || !haveSamples || !haveData) {
        return false;
    }
    if (bytes.size() != static_cast<size_t>(samples) * 2u) {
        return false;
    }

    std::vector<int16_t> pcm(static_cast<size_t>(samples));
    for (size_t index = 0; index < pcm.size(); ++index) {
        const uint16_t raw = static_cast<uint16_t>(bytes[index * 2]) |
            static_cast<uint16_t>(static_cast<uint16_t>(bytes[index * 2 + 1]) << 8);
        pcm[index] = static_cast<int16_t>(raw);
    }
    out = std::move(pcm);
    return true;
}


// ---- Canales genéricos de dispositivo (CR-184) ------------------------------

namespace {

bool IsLowerHex(std::string_view text) {
    for (const char c : text) {
        if (!((c >= '0' && c <= '9') || (c >= 'a' && c <= 'f'))) {
            return false;
        }
    }
    return true;
}

// UTF-8 válido (sin sobrelargos, sin surrogates, sin truncar): el texto del
// teclado llega así desde Android y el host lo aplica a su form.
bool IsValidUtf8(std::string_view text) {
    size_t index = 0;
    while (index < text.size()) {
        const unsigned char first = static_cast<unsigned char>(text[index]);
        size_t extra = 0;
        uint32_t code = 0;
        if (first < 0x80) {
            ++index;
            continue;
        } else if ((first & 0xE0) == 0xC0) {
            extra = 1;
            code = first & 0x1F;
            if (code < 0x2) {
                return false;
            }
        } else if ((first & 0xF0) == 0xE0) {
            extra = 2;
            code = first & 0x0F;
        } else if ((first & 0xF8) == 0xF0) {
            extra = 3;
            code = first & 0x07;
        } else {
            return false;
        }
        if (index + extra >= text.size()) {
            return false;
        }
        for (size_t offset = 1; offset <= extra; ++offset) {
            const unsigned char next = static_cast<unsigned char>(text[index + offset]);
            if ((next & 0xC0) != 0x80) {
                return false;
            }
            code = (code << 6) | (next & 0x3F);
        }
        if ((extra == 2 && code < 0x800) || (extra == 3 && code < 0x10000) ||
            code > 0x10FFFF || (code >= 0xD800 && code <= 0xDFFF)) {
            return false;
        }
        index += extra + 1;
    }
    return true;
}

}  // namespace

bool ParseKeyboardInput(std::string_view line, KeyboardInput& out) {
    Scanner scanner(line);
    if (!scanner.accept('{')) {
        return false;
    }

    bool haveType = false;
    bool haveAction = false;
    bool haveText = false;
    KeyboardAction action = KeyboardAction::Update;
    std::string encoded;

    bool first = true;
    for (;;) {
        if (scanner.accept('}')) {
            break;
        }
        if (!first && !scanner.accept(',')) {
            return false;
        }
        first = false;

        std::string key;
        if (!scanner.parseString(key) || !scanner.accept(':')) {
            return false;
        }
        if (key == "type") {
            std::string type;
            if (!scanner.parseString(type) || type != "keyboard_input" || haveType) {
                return false;
            }
            haveType = true;
        } else if (key == "action") {
            std::string name;
            if (haveAction || !scanner.parseString(name)) {
                return false;
            }
            if (name == "update") {
                action = KeyboardAction::Update;
            } else if (name == "confirm") {
                action = KeyboardAction::Confirm;
            } else if (name == "cancel") {
                action = KeyboardAction::Cancel;
            } else {
                return false;
            }
            haveAction = true;
        } else if (key == "text") {
            if (haveText || !scanner.parseString(encoded)) {
                return false;
            }
            haveText = true;
        } else {
            // deny_unknown_fields: el Servidor cerraría el canal por esto.
            return false;
        }
    }

    if (!scanner.atEnd() || !haveType || !haveAction || !haveText) {
        return false;
    }
    if (action != KeyboardAction::Update) {
        if (!encoded.empty()) {
            return false;
        }
        out.action = action;
        out.textUtf8.clear();
        return true;
    }

    // El texto del form viaja completo en base64url (≤ 2048 B; vacío es válido).
    std::vector<uint8_t> decoded;
    if (!DecodeBase64Url(encoded, decoded) || decoded.size() > 2048) {
        return false;
    }
    const std::string_view text{reinterpret_cast<const char*>(decoded.data()), decoded.size()};
    if (!IsValidUtf8(text)) {
        return false;
    }
    out.action = action;
    out.textUtf8.assign(text);
    return true;
}

std::string BuildKeyboardRequestLine(bool on, std::string_view textUtf8, unsigned maxLength) {
    if (!on) {
        return "{\"type\":\"keyboard_request\",\"on\":false}";
    }
    unsigned clamped = maxLength;
    if (clamped < 1) {
        clamped = 1;
    } else if (clamped > 4096) {
        clamped = 4096;
    }
    return std::string("{\"type\":\"keyboard_request\",\"on\":true,\"text\":\"") +
        Base64UrlEncode(reinterpret_cast<const uint8_t*>(textUtf8.data()), textUtf8.size()) +
        "\",\"max_length\":" + std::to_string(clamped) + "}";
}

bool ParseNfcTag(std::string_view line, NfcTag& out) {
    Scanner scanner(line);
    if (!scanner.accept('{')) {
        return false;
    }

    bool haveType = false;
    bool havePresent = false;
    bool present = false;
    bool haveUid = false;
    bool haveData = false;
    std::string uid;
    std::vector<uint8_t> dump;

    bool first = true;
    for (;;) {
        if (scanner.accept('}')) {
            break;
        }
        if (!first && !scanner.accept(',')) {
            return false;
        }
        first = false;

        std::string key;
        if (!scanner.parseString(key) || !scanner.accept(':')) {
            return false;
        }
        if (key == "type") {
            std::string type;
            if (!scanner.parseString(type) || type != "amiibo_tag" || haveType) {
                return false;
            }
            haveType = true;
        } else if (key == "present") {
            if (havePresent || !scanner.parseBool(present)) {
                return false;
            }
            havePresent = true;
        } else if (key == "uid") {
            if (haveUid || !scanner.parseString(uid)) {
                return false;
            }
            haveUid = true;
        } else if (key == "data") {
            std::string encoded;
            // 540 B en base64url nunca pasan de 720 caracteres.
            if (haveData || !scanner.parseString(encoded) || encoded.size() > 720 ||
                !DecodeBase64Url(encoded, dump)) {
                return false;
            }
            haveData = true;
        } else {
            return false;
        }
    }

    if (!scanner.atEnd() || !haveType || !havePresent) {
        return false;
    }
    if (!present) {
        // `present:false` va exactamente sin `uid` ni `data`.
        if (haveUid || haveData) {
            return false;
        }
        out = NfcTag{};
        return true;
    }
    if (!haveUid || !haveData || uid.size() != 14 || !IsLowerHex(uid) ||
        dump.size() != 540) {
        return false;
    }

    out = NfcTag{};
    out.present = true;
    out.uid = std::move(uid);
    std::copy_n(dump.begin(), out.data.size(), out.data.begin());
    return true;
}

std::string BuildRumbleLine(const uint8_t* pattern, size_t length) {
    if (length > 120 || (pattern == nullptr && length != 0)) {
        return {};
    }
    return std::string("{\"type\":\"rumble\",\"length\":") + std::to_string(length) +
        ",\"data\":\"" + Base64UrlEncode(pattern, length) + "\"}";
}

std::string BuildStatsLine(unsigned long windowMs, bool hardwareActive, unsigned inWidth,
    unsigned inHeight, unsigned outWidth, unsigned outHeight, std::string_view stagesJson,
    std::string_view eventsJson) {
    std::string line = "{\"type\":\"video_stage_stats\",";
    line += "\"window_ms\":" + std::to_string(windowMs);
    line += ",\"hw\":" + std::string(hardwareActive ? "true" : "false");
    line += ",\"in_w\":" + std::to_string(inWidth);
    line += ",\"in_h\":" + std::to_string(inHeight);
    line += ",\"out_w\":" + std::to_string(outWidth);
    line += ",\"out_h\":" + std::to_string(outHeight);
    line += ",\"stages\":[" + std::string(stagesJson) + "]";
    line += ",\"events\":[" + std::string(eventsJson) + "]";
    line += '}';
    return line;
}

std::string BuildMediaStartLine(std::string_view gameId) {
    return "{\"type\":\"game_media_start\",\"game_id\":\"" + std::string(gameId) + "\"}";
}

std::string BuildAudioStartLine(std::string_view gameId, uint32_t rate, unsigned channels) {
    return "{\"type\":\"game_audio_start\",\"game_id\":\"" + std::string(gameId) +
        "\",\"rate\":" + std::to_string(rate) + ",\"channels\":" +
        std::to_string(channels) + ",\"sample_fmt\":\"s16le\"}";
}

std::string BuildAudioStopLine(std::string_view gameId) {
    return "{\"type\":\"game_audio_stop\",\"game_id\":\"" + std::string(gameId) + "\"}";
}

std::string BuildAudioChunkLine(std::string_view gameId, uint64_t seq, uint64_t timestampMs,
    std::string_view pcmBase64Url) {
    return "{\"type\":\"game_audio_chunk\",\"game_id\":\"" + std::string(gameId) +
        "\",\"seq\":" + std::to_string(seq) + ",\"ts\":" + std::to_string(timestampMs) +
        ",\"data\":\"" + std::string(pcmBase64Url) + "\"}";
}

void BuildMediaFrameHeader(uint8_t* header, uint64_t gfn, uint64_t timestampUs, bool idr,
    uint16_t width, uint16_t height, uint32_t length) {
    if (header == nullptr) {
        return;
    }
    for (size_t byte = 0; byte < kMediaFrameHeaderBytes; ++byte) {
        header[byte] = 0;
    }
    auto store16 = [&](size_t offset, uint16_t value) {
        header[offset] = static_cast<uint8_t>(value);
        header[offset + 1] = static_cast<uint8_t>(value >> 8);
    };
    auto store32 = [&](size_t offset, uint32_t value) {
        for (size_t byte = 0; byte < 4; ++byte) {
            header[offset + byte] = static_cast<uint8_t>(value >> (8 * byte));
        }
    };
    auto store64 = [&](size_t offset, uint64_t value) {
        for (size_t byte = 0; byte < 8; ++byte) {
            header[offset + byte] = static_cast<uint8_t>(value >> (8 * byte));
        }
    };
    store16(0, kMediaFrameMagic);
    store64(2, gfn);
    store64(10, timestampUs);
    header[18] = idr ? 1 : 0;
    store16(19, width);
    store16(21, height);
    store32(23, length);
    header[27] = kMediaFrameFormatH264;
}

bool IsInputResetLine(std::string_view line) {
    return line.find("\"input_reset\"") != std::string_view::npos && line.find("\"type\"") != std::string_view::npos;
}

}  // namespace twinpad::sdk
