#include "twinpad/sdk/Video/TwinpadH264.h"
#include "twinpad/sdk/Video/TwinpadConvert.h"
#include "twinpad/sdk/Video/TwinpadScale.h"

#include <wels/codec_api.h>

#include <algorithm>
#include <chrono>
#include <memory>

namespace twinpad::sdk {
namespace {

// Límites del panel en SPEC-003 §4: 16..3840 x 16..2160.
constexpr uint32_t kMinDimension = 16;
constexpr uint32_t kMaxWidth = 3840;
constexpr uint32_t kMaxHeight = 2160;

// 8 Mbps bastan para texto y mapas por loopback, y mantienen el frame muy por
// debajo del JPEG de calidad 80 que sustituyen.
constexpr int kBitrateKbps = 8000;

// CR-192: presupuesto de rate-control, no cadencia (CR-029: ninguna capa fija
// el ritmo). Con 30 el rate-control repartía el bitrate como si hubiera 30
// frames por segundo, así que a 60 el frame real recibía la mitad del
// presupuesto de bits y el VUI declaraba 30 fps. 60 cubre el contenido hasta
// 60 fps sin imponer tope: el encoder emite cada frame que recibe.
constexpr float kFrameRate = 60.0f;

// Keyframe de respaldo. El servidor pide uno al entrar un cliente
// (`video_force_idr`); esto cubre el caso de que esa línea se pierda. 60 es
// un segundo a 60 fps.
constexpr int kIntraPeriod = 60;

// CR-225: IDR de respaldo del backend por hardware. Coincide con el GOP que
// se declara al backend (`fps * 2` = 120 frames a 60 fps).
constexpr int64_t kHardwareIntraPeriodFrames = 120;

// Slice único = un solo hilo de codificación, y a 1080p eso deja el panel en
// una fracción de la tasa que pide SPEC-003. Cuatro slices con
// `iMultipleThreadIdc` paralelizan el encoder en CPU (el mismo ajuste del
// adaptador de Cemu). El slice partido no cambia el wire: los NAL se
// concatenan en una sola access unit.
constexpr uint32_t kSliceCount = 4;

uint32_t evenDimension(uint32_t value, uint32_t limit) {
    return std::clamp(value, kMinDimension, limit) & ~1u;
}

}  // namespace

void scaleRgbaNearest(const uint8_t* src, uint32_t srcWidth, uint32_t srcHeight,
    uint32_t dstWidth, uint32_t dstHeight, std::vector<uint8_t>& out) {
    out.resize(static_cast<size_t>(dstWidth) * dstHeight * 4);
    if (src == nullptr || srcWidth == 0 || srcHeight == 0 || dstWidth == 0 || dstHeight == 0) {
        out.clear();
        return;
    }
    if (srcWidth == dstWidth && srcHeight == dstHeight) {
        std::copy(src, src + static_cast<size_t>(srcWidth) * srcHeight * 4, out.begin());
        return;
    }

    // Mapa de columnas precalculado: el índice no depende de la fila y así el
    // bucle interno queda en un lookup por píxel en vez de una división.
    std::vector<uint32_t> columns(dstWidth);
    for (uint32_t x = 0; x < dstWidth; ++x) {
        columns[x] = std::min(srcWidth - 1, x * srcWidth / dstWidth);
    }
    for (uint32_t y = 0; y < dstHeight; ++y) {
        const uint32_t srcRow = std::min(srcHeight - 1, y * srcHeight / dstHeight);
        const uint8_t* row = src + static_cast<size_t>(srcRow) * srcWidth * 4;
        uint8_t* dstRow = out.data() + static_cast<size_t>(y) * dstWidth * 4;
        for (uint32_t x = 0; x < dstWidth; ++x) {
            const uint8_t* pixel = row + static_cast<size_t>(columns[x]) * 4;
            std::copy(pixel, pixel + 4, dstRow + static_cast<size_t>(x) * 4);
        }
    }
}

namespace {

uint8_t nalType(const uint8_t* data, size_t size) {
    size_t index = 0;
    if (size >= 4 && data[0] == 0 && data[1] == 0 && data[2] == 0 && data[3] == 1) {
        index = 4;
    } else if (size >= 3 && data[0] == 0 && data[1] == 0 && data[2] == 1) {
        index = 3;
    }
    return index < size ? static_cast<uint8_t>(data[index] & 0x1F) : 0;
}

}  // namespace

struct H264Encoder::Impl {
    ISVCEncoder* encoder = nullptr;
    std::unique_ptr<hw::TwinpadHardwareEncoder> hardware;
};

H264Encoder::~H264Encoder() {
    destroy();
}

void H264Encoder::destroy() {
    if (mImpl == nullptr) {
        return;
    }
    mImpl->hardware.reset();
    mHardwareUsed = false;
    if (mImpl->encoder != nullptr) {
        mImpl->encoder->Uninitialize();
        WelsDestroySVCEncoder(mImpl->encoder);
        mImpl->encoder = nullptr;
    }
    delete mImpl;
    mImpl = nullptr;
    mWidth = 0;
    mHeight = 0;
}

bool H264Encoder::ensureEncoder(uint32_t width, uint32_t height, int bitrateKbps) {
    if (mImpl != nullptr && (mImpl->encoder != nullptr || mImpl->hardware != nullptr) &&
        width == mWidth && height == mHeight && bitrateKbps == mBitrateKbps &&
        mHardwareUsed == (mImpl->hardware != nullptr) &&
        (mImpl->hardware != nullptr) == mHardwareEnabled) {
        return true;
    }
    destroy();

    // Backend por hardware primero (CR-039/CR-041 del repo): con soporte y
    // preferencia activa baja la CPU del host de forma notable. Si no hay
    // candidato que cumpla el contrato (Baseline/Main, nivel <= 4.2, sin
    // B-frames), se cae a OpenH264 sin que el host lo note.
    if (mHardwareEnabled) {
        if (auto hardware = hw::TwinpadHardwareEncoder::TryCreate(
                static_cast<uint16_t>(width), static_cast<uint16_t>(height),
                static_cast<uint8_t>(kFrameRate), static_cast<uint32_t>(bitrateKbps))) {
            if (mImpl == nullptr) {
                mImpl = new Impl{};
            }
            mImpl->hardware = std::move(hardware);
            mHardwareUsed = true;
            mWidth = width;
            mHeight = height;
            mBitrateKbps = bitrateKbps;
            mFrameIndex = 0;
            // CR-191: la época del timestamp NO se reinicia al recrear el
            // encoder. Reiniciarla dejaba `ts_capture_us` por debajo del de la
            // AU anterior, y el relay del Servidor y el decodificador
            // descartan toda AU con timestamp no creciente: al cambiar de
            // resolución la imagen se quedaba congelada en los cuatro hosts.
            if (mEpochUs == 0) {
                mEpochUs = static_cast<uint64_t>(
                    std::chrono::duration_cast<std::chrono::microseconds>(
                        std::chrono::steady_clock::now().time_since_epoch())
                        .count());
            }
            return true;
        }
    }

    ISVCEncoder* encoder = nullptr;
    if (WelsCreateSVCEncoder(&encoder) != 0 || encoder == nullptr) {
        return false;
    }

    SEncParamExt params{};
    encoder->GetDefaultParams(&params);
    params.iUsageType = SCREEN_CONTENT_REAL_TIME;
    params.iPicWidth = static_cast<int>(width);
    params.iPicHeight = static_cast<int>(height);
    params.iTargetBitrate = bitrateKbps * 1000;
    params.iRCMode = RC_BITRATE_MODE;
    params.fMaxFrameRate = kFrameRate;
    params.iTemporalLayerNum = 1;
    params.iSpatialLayerNum = 1;
    params.uiIntraPeriod = kIntraPeriod;
    params.eSpsPpsIdStrategy = CONSTANT_ID;
    params.bPrefixNalAddingCtrl = false;
    params.bEnableDenoise = false;
    // Igual que el adaptador de Cemu: el IDR se controla con kIntraPeriod y
    // `video_force_idr`, no con detección de cambio de escena (los paneles de UI
    // cambian a menudo y cada IDR cuesta varios frames de bitrate).
    params.bEnableSceneChangeDetect = false;
    params.bEnableFrameSkip = false;
    params.bEnableAdaptiveQuant = true;
    params.bEnableLongTermReference = false;
    params.iNumRefFrame = 1;
    // CAVLC es obligatorio en Baseline: CABAC solo existe en Main y superiores.
    params.iEntropyCodingModeFlag = 0;
    params.iComplexityMode = LOW_COMPLEXITY;

    SSpatialLayerConfig& layer = params.sSpatialLayers[0];
    layer.uiProfileIdc = PRO_BASELINE;
    layer.uiLevelIdc = LEVEL_4_2;
    layer.iVideoWidth = static_cast<int>(width);
    layer.iVideoHeight = static_cast<int>(height);
    layer.fFrameRate = kFrameRate;
    layer.iSpatialBitrate = bitrateKbps * 1000;
    // El relay UDP concede crédito por el bitrate configurado. Dejar que el
    // encoder emita hasta 2x provocaba ráfagas que el relay descartaba y que
    // activaban la escalera de congestión (frames perdidos a 720p/1080p).
    layer.iMaxSpatialBitrate = bitrateKbps * 1000;
    // Slices paralelos: OpenH264 solo usa más de un hilo si la imagen va
    // partida (un slice único ignora `iMultipleThreadIdc`).
    layer.sSliceArgument.uiSliceMode = SM_FIXEDSLCNUM_SLICE;
    layer.sSliceArgument.uiSliceNum = kSliceCount;
    params.iMultipleThreadIdc = static_cast<unsigned short>(kSliceCount);

    if (encoder->InitializeExt(&params) != cmResultSuccess) {
        WelsDestroySVCEncoder(encoder);
        return false;
    }

    if (mImpl == nullptr) {
        mImpl = new Impl{};
    }
    mImpl->encoder = encoder;
    mHardwareUsed = false;
    mWidth = width;
    mHeight = height;
    mBitrateKbps = bitrateKbps;
    // CR-191: misma razón que en el camino por hardware: la época se fija con
    // el primer encoder y sobrevive a las recreaciones.
    if (mEpochUs == 0) {
        mEpochUs = static_cast<uint64_t>(
            std::chrono::duration_cast<std::chrono::microseconds>(
                std::chrono::steady_clock::now().time_since_epoch())
                .count());
    }
    return true;
}

bool H264Encoder::encode(const uint8_t* rgba, uint32_t width, uint32_t height,
    const VideoConfig& config, bool forceIdr, std::vector<uint8_t>& annexB,
    uint64_t& timestampUs, bool& idr) {
    annexB.clear();
    timestampUs = 0;
    idr = false;

    if (rgba == nullptr) {
        return false;
    }
    // I420 necesita dimensiones pares; el panel puede llegar impar por un
    // recorte de la ventana, así que se descarta la última fila/columna.
    width &= ~1u;
    height &= ~1u;
    if (width < kMinDimension || height < kMinDimension || width > kMaxWidth ||
        height > kMaxHeight) {
        return false;
    }

    // Resolución de emisión: la de `video_config` si la pide, o la nativa del
    // panel (centinela 0/0 de SPEC-003 §4).
    const uint32_t targetWidth =
        config.width != 0 ? evenDimension(config.width, kMaxWidth) : width;
    const uint32_t targetHeight =
        config.height != 0 ? evenDimension(config.height, kMaxHeight) : height;
    const int bitrateKbps = std::clamp(config.bitrateKbps, 1000, 30000);

    // CR-179: `video_config` fija el marco de emisión, no la geometría. El
    // contenido conserva su relación de aspecto (centrado con barras negras)
    // y el frame codificado mide exactamente el marco pedido.
    const FitRect fit = fitPreservingAspect(width, height, targetWidth, targetHeight);

    if (!ensureEncoder(targetWidth, targetHeight, bitrateKbps)) {
        return false;
    }
    // CR-193: la ruta de entrada devuelve el táctil a esta región.
    mFit = fit;

    const uint64_t nowUs = static_cast<uint64_t>(
        std::chrono::duration_cast<std::chrono::microseconds>(
            std::chrono::steady_clock::now().time_since_epoch())
            .count());
    // CR-191: estrictamente creciente aunque el frame anterior fuera del
    // encoder destruido; el wire y el relay exigen ts creciente.
    timestampUs = nowUs > mEpochUs ? nowUs - mEpochUs : 0;
    if (timestampUs <= mLastTimestampUs) {
        timestampUs = mLastTimestampUs + 1;
    }

    // CR-192: una sola pasada al formato que consume el backend, con el
    // encuadre aplicado al vuelo y repartida por filas.
    const bool nv12 = mImpl->hardware != nullptr && mImpl->hardware->UsesNv12();
    convertRgbaToPlanar(rgba, width, height, mWidth, mHeight, fit, nv12,
        convertThreadCount(mHeight), nv12 ? mNv12 : mI420);

    mLastTimestampUs = timestampUs;
    if (mImpl->hardware != nullptr) {
        const uint32_t lumaSize = mWidth * mHeight;
        const uint32_t chromaSize = lumaSize / 4;
        std::vector<uint8_t>& planes = nv12 ? mNv12 : mI420;
        const uint8_t* planeU = planes.data() + lumaSize;
        const uint8_t* planeV = nv12 ? nullptr : planeU + chromaSize;
        // CR-225: algunos backends (AMF) ignoran `gop_size` y no emiten IDR
        // periódicas. La app descarta P-frames hasta una IDR tras un hueco
        // o desbordamiento del backlog; sin esta IDR de respaldo la imagen
        // queda congelada hasta reconectar. Mismo periodo que el GOP
        // declarado al backend (`fps * 2` = 120 frames a 60 fps).
        const bool periodicIdr = mFrameIndex > 0 &&
            (mFrameIndex % kHardwareIntraPeriodFrames) == 0;
        if (!mImpl->hardware->Encode(planes.data(), planeU, planeV,
                static_cast<int>(mWidth), static_cast<int>(mHeight), mFrameIndex,
                forceIdr || periodicIdr, annexB)) {
            // Frame almacenado en el pipeline del encoder o error del backend:
            // no hay AU en este frame (el siguiente la trae).
            return false;
        }
        ++mFrameIndex;
    } else {
        if (forceIdr) {
            mImpl->encoder->ForceIntraFrame(true);
        }
        if (!encodeOpenH264(annexB, idr)) {
            return false;
        }
        return true;
    }

    // Una AU de hardware también trae SPS/PPS delante cuando es IDR, pero el
    // backend puede devolver una AU sin keyframe: se detecta igual que en CPU.
    size_t index = 0;
    size_t prefix = 0;
    bool hasSps = false;
    bool hasPps = false;
    bool hasIdr = false;
    while (index < annexB.size()) {
        index = hw::FindAnnexBStartCode(annexB.data(), annexB.size(), index, prefix);
        if (index == std::string::npos) {
            break;
        }
        const size_t header = index + prefix;
        if (header >= annexB.size()) {
            break;
        }
        switch (annexB[header] & 0x1F) {
        case 7: hasSps = true; break;
        case 8: hasPps = true; break;
        case 5: hasIdr = true; break;
        default: break;
        }
        index = header;
    }
    if (annexB.empty()) {
        return false;
    }
    idr = hasIdr && hasSps && hasPps;
    return true;
}

bool H264Encoder::encodeOpenH264(std::vector<uint8_t>& annexB, bool& idr) {
    SSourcePicture picture{};
    picture.iColorFormat = videoFormatI420;
    picture.iPicWidth = static_cast<int>(mWidth);
    picture.iPicHeight = static_cast<int>(mHeight);
    picture.iStride[0] = static_cast<int>(mWidth);
    picture.iStride[1] = static_cast<int>(mWidth / 2);
    picture.iStride[2] = static_cast<int>(mWidth / 2);
    picture.pData[0] = mI420.data();
    picture.pData[1] = mI420.data() + mWidth * mHeight;
    picture.pData[2] = mI420.data() + mWidth * mHeight + mWidth * mHeight / 4;
    picture.uiTimeStamp = mLastTimestampUs / 1000;

    SFrameBSInfo info{};
    if (mImpl->encoder->EncodeFrame(&picture, &info) != cmResultSuccess) {
        return false;
    }
    if (info.eFrameType == videoFrameTypeSkip || info.eFrameType == videoFrameTypeInvalid) {
        return false;
    }

    bool hasSps = false;
    bool hasPps = false;
    bool hasIdr = false;
    annexB.reserve(static_cast<size_t>(info.iFrameSizeInBytes));
    for (int layerIndex = 0; layerIndex < info.iLayerNum; ++layerIndex) {
        const SLayerBSInfo& layer = info.sLayerInfo[layerIndex];
        size_t offset = 0;
        for (int nalIndex = 0; nalIndex < layer.iNalCount; ++nalIndex) {
            const int nalSize = layer.pNalLengthInByte[nalIndex];
            if (nalSize <= 0) {
                continue;
            }
            const uint8_t* nal = layer.pBsBuf + offset;
            annexB.insert(annexB.end(), nal, nal + nalSize);
            switch (nalType(nal, static_cast<size_t>(nalSize))) {
            case 7: hasSps = true; break;
            case 8: hasPps = true; break;
            case 5: hasIdr = true; break;
            default: break;
            }
            offset += static_cast<size_t>(nalSize);
        }
    }

    if (annexB.empty()) {
        return false;
    }
    // Un IDR sin SPS/PPS delante no es decodificable por un cliente que acaba
    // de entrar, así que no se anuncia como tal.
    idr = hasIdr && hasSps && hasPps;
    return true;
}

}  // namespace twinpad::sdk
