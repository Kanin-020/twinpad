// Conversión del marco de emisión a plano 4:2:0 (CR-192, SPEC-003 §4.1).
//
// El frame llega en RGBA del readback del panel y el codificador consume I420
// (OpenH264) o NV12 (backends por hardware). Antes se hacía en tres recorridos
// completos del frame —escalado nearest a un RGBA intermedio, conversión a I420
// y reordenación del croma para NV12— y a 1080p eso costaba ~7 ms por frame de
// un presupuesto de 16,6 ms (60 fps). Aquí es una sola pasada con el encuadre
// de CR-179 aplicado al vuelo, repartida por bandas de filas: medido a 1080p,
// ~2,5 ms con 4 hilos.
//
// Valores idénticos a los de antes: BT.601 de rango limitado (negro = Y 16,
// croma 128), que es lo que espera un decodificador H.264 corriente. Los
// paneles son opacos: el alfa del readback se descarta.
#pragma once

#include "twinpad/sdk/Video/TwinpadScale.h"

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <thread>
#include <vector>

namespace twinpad::sdk {

// Tope de hilos del reparto: 4 bandas ya dejan la conversión por debajo de 3 ms
// a 1080p y más hilos añaden coste de creación sin ganancia medible.
constexpr uint32_t kMaxConvertThreads = 4;

struct PlanarMaps {
    std::vector<uint32_t> sourceColumn; // destino x → columna de origen (o kNoSource)
    std::vector<uint32_t> sourceRow;    // destino y → fila de origen (o kNoSource)
};

constexpr uint32_t kNoSource = UINT32_MAX;

inline PlanarMaps buildPlanarMaps(uint32_t srcWidth, uint32_t srcHeight, uint32_t dstWidth,
    uint32_t dstHeight, const FitRect& fit) {
    PlanarMaps maps;
    maps.sourceColumn.assign(dstWidth, kNoSource);
    maps.sourceRow.assign(dstHeight, kNoSource);
    if (srcWidth == 0 || srcHeight == 0 || fit.width == 0 || fit.height == 0) {
        return maps;
    }
    for (uint32_t x = 0; x < fit.width; ++x) {
        maps.sourceColumn[fit.x + x] =
            std::min(srcWidth - 1, static_cast<uint32_t>(static_cast<uint64_t>(x) * srcWidth / fit.width));
    }
    for (uint32_t y = 0; y < fit.height; ++y) {
        maps.sourceRow[fit.y + y] =
            std::min(srcHeight - 1, static_cast<uint32_t>(static_cast<uint64_t>(y) * srcHeight / fit.height));
    }
    return maps;
}

// Convierte un par de filas de destino (2k, 2k+1) completo: luma de las dos
// filas y el croma compartido del bloque 2x2.
inline void convertRowPair(const uint8_t* src, uint32_t srcWidth, uint32_t dstWidth,
    const PlanarMaps& maps, bool nv12, uint32_t pairRow, uint8_t* luma, uint8_t* planeU,
    uint8_t* planeV) {
    const uint32_t topRow = pairRow * 2;
    const uint32_t row0 = maps.sourceRow[topRow];
    const uint32_t row1 = maps.sourceRow[topRow + 1];
    const uint8_t* source0 = row0 == kNoSource ? nullptr : src + static_cast<size_t>(row0) * srcWidth * 4;
    const uint8_t* source1 = row1 == kNoSource ? nullptr : src + static_cast<size_t>(row1) * srcWidth * 4;
    uint8_t* luma0 = luma + static_cast<size_t>(topRow) * dstWidth;
    uint8_t* luma1 = luma0 + dstWidth;
    // I420: cada plano de croma tiene `dstWidth/2` bytes por fila. NV12: una
    // sola fila UV de `dstWidth` bytes (U y V intercalados).
    const size_t chromaIndex = static_cast<size_t>(pairRow) * (nv12 ? dstWidth : dstWidth / 2);
    uint8_t* chromaU = planeU + chromaIndex;
    uint8_t* chromaV = planeV == nullptr ? nullptr : planeV + chromaIndex;

    for (uint32_t column = 0; column < dstWidth; column += 2) {
        int r = 0;
        int g = 0;
        int b = 0;
        // Cuatro píxeles del bloque 2x2; fuera del encuadre el píxel es negro
        // opaco (0,0,0), que es lo que rellenaba el RGBA intermedio.
        for (uint32_t dy = 0; dy < 2; ++dy) {
            const uint8_t* source = dy == 0 ? source0 : source1;
            uint8_t* lumaRow = dy == 0 ? luma0 : luma1;
            for (uint32_t dx = 0; dx < 2; ++dx) {
                const uint32_t sourceX = maps.sourceColumn[column + dx];
                int pixelR = 0;
                int pixelG = 0;
                int pixelB = 0;
                if (source != nullptr && sourceX != kNoSource) {
                    const uint8_t* pixel = source + static_cast<size_t>(sourceX) * 4;
                    pixelR = pixel[0];
                    pixelG = pixel[1];
                    pixelB = pixel[2];
                }
                lumaRow[column + dx] = static_cast<uint8_t>(
                    std::clamp(((66 * pixelR + 129 * pixelG + 25 * pixelB + 128) >> 8) + 16, 0, 255));
                r += pixelR;
                g += pixelG;
                b += pixelB;
            }
        }
        // Suma de 4 píxeles sin dividir: el factor 4 se cancela al pasar de
        // 8 bits de precisión a la media del bloque 2x2.
        const int cbValue = ((-38 * r - 74 * g + 112 * b + 512) >> 10) + 128;
        const int crValue = ((112 * r - 94 * g - 18 * b + 512) >> 10) + 128;
        const auto u = static_cast<uint8_t>(std::clamp(cbValue, 0, 255));
        const auto v = static_cast<uint8_t>(std::clamp(crValue, 0, 255));
        if (nv12) {
            // NV12: UV intercalados en una sola fila de croma.
            chromaU[column] = u;
            chromaU[column + 1] = v;
        } else {
            chromaU[column / 2] = u;
            chromaV[column / 2] = v;
        }
    }
}

inline void convertRgbaToPlanar(const uint8_t* src, uint32_t srcWidth, uint32_t srcHeight, uint32_t dstWidth,
    uint32_t dstHeight, const FitRect& fit, bool nv12, unsigned threadCount,
    std::vector<uint8_t>& out) {
    const size_t lumaSize = static_cast<size_t>(dstWidth) * dstHeight;
    const size_t chromaSize = lumaSize / 2;
    if (out.size() != lumaSize + chromaSize) {
        out.resize(lumaSize + chromaSize);
    }
    // Relleno negro de rango limitado (Y 16, croma 128) y luego el encuadre.
    std::memset(out.data(), 16, lumaSize);
    std::memset(out.data() + lumaSize, 128, chromaSize);
    if (src == nullptr || srcWidth == 0 || srcHeight == 0 || fit.width == 0 || fit.height == 0) {
        return;
    }
    // Los mapas son dos arrays de índices (≈3 000 divisiones por frame): se
    // rehacen cada vez en vez de mantener estado que pueda quedar viejo.
    const PlanarMaps maps = buildPlanarMaps(srcWidth, srcHeight, dstWidth, dstHeight, fit);

    uint8_t* luma = out.data();
    uint8_t* planeU = out.data() + lumaSize;
    uint8_t* planeV = nv12 ? nullptr : planeU + chromaSize / 2;
    const uint32_t pairCount = dstHeight / 2;
    const unsigned bands = std::max(1u, std::min(threadCount, pairCount));
    const auto runBand = [&](uint32_t fromPair, uint32_t toPair) {
        for (uint32_t pair = fromPair; pair < toPair; ++pair) {
            convertRowPair(src, srcWidth, dstWidth, maps, nv12, pair, luma, planeU, planeV);
        }
    };
    if (bands == 1) {
        runBand(0, pairCount);
        return;
    }
    const uint32_t bandPairs = pairCount / bands;
    std::vector<std::thread> workers;
    workers.reserve(bands - 1);
    for (unsigned index = 1; index < bands; ++index) {
        const uint32_t fromPair = index * bandPairs;
        const uint32_t toPair = index + 1 == bands ? pairCount : fromPair + bandPairs;
        workers.emplace_back(runBand, fromPair, toPair);
    }
    runBand(0, bandPairs);
    for (auto& worker : workers) {
        worker.join();
    }
}

// El reparto solo compensa en marcos grandes: por debajo de este alto, el
// coste de crear y juntar los hilos se come la ganancia.
constexpr uint32_t kThreadedConvertMinHeight = 360;

inline unsigned convertThreadCount(uint32_t dstHeight) {
    if (dstHeight < kThreadedConvertMinHeight) {
        return 1;
    }
    const unsigned available = std::max(1u, std::thread::hardware_concurrency());
    return std::min(available, kMaxConvertThreads);
}

}  // namespace twinpad::sdk
