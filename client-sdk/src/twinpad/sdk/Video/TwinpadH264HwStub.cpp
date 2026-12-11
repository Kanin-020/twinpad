#include "twinpad/sdk/Video/TwinpadH264Hw.h"

#include <exception>

// Sin FFmpeg no hay backend por hardware: el SDK codifica con OpenH264 y el
// resto del contrato (NAL, perfiles) sigue disponible para los tests.
namespace twinpad::sdk::hw {

std::unique_ptr<TwinpadHardwareEncoder> TwinpadHardwareEncoder::TryCreate(
    uint16_t, uint16_t, uint8_t, uint32_t) {
    return nullptr;
}

TwinpadHardwareEncoder::TwinpadHardwareEncoder(Impl* impl, std::string name, bool nv12,
    bool hardwareFrames)
    : m_impl(impl), m_name(std::move(name)), m_nv12(nv12), m_hardwareFrames(hardwareFrames) {}

TwinpadHardwareEncoder::~TwinpadHardwareEncoder() = default;

bool TwinpadHardwareEncoder::Encode(const uint8_t* planeY, const uint8_t* planeU,
    const uint8_t* planeV, int width, int height, int64_t frameIndex, bool forceIdr,
    std::vector<uint8_t>& output) {
    (void)planeY;
    (void)planeU;
    (void)planeV;
    (void)width;
    (void)height;
    (void)frameIndex;
    (void)forceIdr;
    output.clear();
    return false;
}

bool TwinpadHardwareEncoder::IsOpen() const {
    return false;
}

bool TwinpadHardwareEncoder::UsesNv12() const {
    return m_nv12;
}

uint16_t TwinpadHardwareEncoder::GetWidth() const {
    return m_width;
}

uint16_t TwinpadHardwareEncoder::GetHeight() const {
    return m_height;
}

uint8_t TwinpadHardwareEncoder::GetFps() const {
    return m_fps;
}

uint32_t TwinpadHardwareEncoder::GetBitrateKbps() const {
    return m_bitrateKbps;
}

}  // namespace twinpad::sdk::hw
