// Encuadre del frame de emisión (CR-179, SPEC-003 §4.1).
//
// La resolución de `video_config` es un presupuesto de calidad y de píxeles,
// no la geometría del contenido: el frame capturado se escala al mayor
// rectángulo con SU relación de aspecto que cabe en el marco pedido, se centra
// y el resto del marco se rellena con negro opaco. El frame codificado mide
// exactamente el marco pedido; la imagen nunca se deforma.
#pragma once

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vector>

namespace twinpad::sdk {

/// Rectángulo del contenido dentro del marco de emisión.
struct FitRect {
    uint32_t width;
    uint32_t height;
    uint32_t x;
    uint32_t y;
};

/// Mayor rectángulo con la relación de aspecto `src` que cabe centrado en
/// `dst`. Aritmética entera (sin coma flotante) y lados pares para I420.
inline FitRect fitPreservingAspect(uint32_t srcWidth, uint32_t srcHeight,
    uint32_t dstWidth, uint32_t dstHeight) {
    if (srcWidth == 0 || srcHeight == 0 || dstWidth == 0 || dstHeight == 0) {
        return FitRect{0, 0, 0, 0};
    }
    uint32_t width = dstWidth;
    uint32_t height = dstHeight;
    // Productos en 64 bits: 3840x2160 no desborda, pero un panel mayor sí.
    if (static_cast<uint64_t>(srcWidth) * dstHeight <= static_cast<uint64_t>(srcHeight) * dstWidth) {
        // Fuente más estrecha que el marco: pillarbox, manda la altura.
        height = dstHeight;
        width = static_cast<uint32_t>(static_cast<uint64_t>(srcWidth) * dstHeight / srcHeight);
    } else {
        // Fuente más ancha que el marco: letterbox, manda el ancho.
        width = dstWidth;
        height = static_cast<uint32_t>(static_cast<uint64_t>(srcHeight) * dstWidth / srcWidth);
    }
    width = std::clamp(width, 2u, dstWidth) & ~1u;
    height = std::clamp(height, 2u, dstHeight) & ~1u;
    return FitRect{width, height, (dstWidth - width) / 2, (dstHeight - height) / 2};
}

/// Copia `src` (RGBA) al marco `dstWidth`x`dstHeight`: contenido escalado
/// nearest-neighbor dentro de `fit`, barras negras opacas alrededor.
inline void letterboxRgba(const uint8_t* src, uint32_t srcWidth, uint32_t srcHeight,
    uint32_t dstWidth, uint32_t dstHeight, const FitRect& fit,
    std::vector<uint8_t>& out) {
    out.assign(static_cast<size_t>(dstWidth) * dstHeight * 4, 0);
    if (src == nullptr || srcWidth == 0 || srcHeight == 0 || dstWidth == 0 ||
        dstHeight == 0 || fit.width == 0 || fit.height == 0) {
        return;
    }
    // Mapa de columnas precalculado: el índice no depende de la fila y evita
    // una división por píxel al escalar a 720p/1080p.
    std::vector<uint32_t> columns(fit.width);
    for (uint32_t x = 0; x < fit.width; ++x) {
        columns[x] = std::min(srcWidth - 1, x * srcWidth / fit.width);
    }
    const size_t contentRowBytes = static_cast<size_t>(fit.width) * 4;
    uint32_t previousSrcRow = UINT32_MAX;
    uint8_t* previousDstRow = nullptr;
    for (uint32_t y = 0; y < fit.height; ++y) {
        const uint32_t srcRow = std::min(srcHeight - 1, y * srcHeight / fit.height);
        uint8_t* dstRow = out.data() + (static_cast<size_t>(fit.y + y) * dstWidth + fit.x) * 4;
        // Al ampliar, varias filas de destino comparten fila de origen: copiar
        // la fila ya escalada es más barato que repetir el mapeo por píxel.
        if (srcRow == previousSrcRow) {
            std::memcpy(dstRow, previousDstRow, contentRowBytes);
            continue;
        }
        previousSrcRow = srcRow;
        previousDstRow = dstRow;
        const uint8_t* row = src + static_cast<size_t>(srcRow) * srcWidth * 4;
        for (uint32_t x = 0; x < fit.width; ++x) {
            std::memcpy(dstRow + static_cast<size_t>(x) * 4,
                row + static_cast<size_t>(columns[x]) * 4, 4);
        }
    }
}

/// Máximo de las coordenadas normalizadas del táctil (SPEC-004 §4).
constexpr uint32_t kTouchMax = 65535;

/// Un eje del táctil: de `value` normalizado sobre el marco de emisión a
/// normalizado sobre el contenido de `fit` (CR-193). Un toque en las barras se
/// pega al borde del contenido: el juego no tiene nada ahí.
inline uint32_t contentTouchAxis(uint32_t value, uint32_t frame, uint32_t offset,
    uint32_t span) {
    if (frame == 0 || span == 0) {
        return value;
    }
    const int64_t shifted = static_cast<int64_t>(std::min(value, kTouchMax)) * frame -
        static_cast<int64_t>(offset) * kTouchMax;
    const int64_t full = static_cast<int64_t>(span) * kTouchMax;
    if (shifted <= 0) {
        return 0;
    }
    if (shifted >= full) {
        return kTouchMax;
    }
    return static_cast<uint32_t>((shifted * kTouchMax + full / 2) / full);
}

/// Posición del táctil sobre la imagen del juego a partir de la posición sobre
/// el frame emitido (barras de CR-179 incluidas). Sin barras no cambia nada.
inline void touchToContent(uint32_t frameWidth, uint32_t frameHeight, const FitRect& fit,
    uint32_t& x, uint32_t& y) {
    if (fit.width == 0 || fit.height == 0) {
        return;
    }
    if (fit.x == 0 && fit.y == 0 && fit.width >= frameWidth && fit.height >= frameHeight) {
        return;
    }
    x = contentTouchAxis(x, frameWidth, fit.x, fit.width);
    y = contentTouchAxis(y, frameHeight, fit.y, fit.height);
}

}  // namespace twinpad::sdk
