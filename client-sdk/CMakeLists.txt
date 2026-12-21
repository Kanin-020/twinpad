cmake_minimum_required(VERSION 3.20)

# SDK de integración de Twinpad (CR-180, ADR-012): el wire, el transporte, el
# H.264 y el encuadre de la Segunda pantalla en un solo sitio. Cada host
# (RetroArch, Cemu, Eden Duo, Dusklight) enlaza esta librería y aporta solo sus
# enganches.
project(twinpad-client-sdk CXX C)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

option(TWINPAD_CLIENT_BUILD_TESTS "Compilar el test de host del SDK" ON)
option(TWINPAD_CLIENT_HARDWARE_ENCODER
    "Codificar con el backend por hardware de FFmpeg cuando el equipo lo soporte" ON)

add_library(twinpad-client STATIC
    src/twinpad_client.cpp
    src/twinpad/sdk/Core/TwinpadProtocol.cpp
    src/twinpad/sdk/Core/TwinpadSocket.cpp
    src/twinpad/sdk/Client/TwinpadClient.cpp
    src/twinpad/sdk/Client/TwinpadMic.cpp
    src/twinpad/sdk/Video/TwinpadH264.cpp
)

target_include_directories(twinpad-client
    PUBLIC include
    PRIVATE src
)

# Los hosts la enlazan en ejecutables y en plugins cargados con dlopen()
# (RetroArch): el código de la librería tiene que ser posición-independiente.
set_target_properties(twinpad-client PROPERTIES POSITION_INDEPENDENT_CODE ON)

find_package(Threads REQUIRED)
target_link_libraries(twinpad-client PUBLIC Threads::Threads)

# OpenH264: en Linux se descubre por pkg-config; en Windows/macOS con
# find_path/find_library (vcpkg o OPENH264_ROOT), sin exigir pkg-config.
find_package(PkgConfig QUIET)
if(PkgConfig_FOUND)
    pkg_check_modules(OPENH264 QUIET IMPORTED_TARGET openh264)
endif()
if(TARGET PkgConfig::OPENH264)
    set(TWINPAD_OPENH264_TARGET PkgConfig::OPENH264)
else()
    find_path(TWINPAD_OPENH264_INCLUDE_DIR
        NAMES wels/codec_api.h
        HINTS ${OPENH264_ROOT} ENV OPENH264_ROOT
        PATH_SUFFIXES include)
    find_library(TWINPAD_OPENH264_LIBRARY
        NAMES openh264 wels
        HINTS ${OPENH264_ROOT} ENV OPENH264_ROOT
        PATH_SUFFIXES lib lib64)
    if(NOT TWINPAD_OPENH264_INCLUDE_DIR OR NOT TWINPAD_OPENH264_LIBRARY)
        message(FATAL_ERROR
            "OpenH264 no encontrado (wels/codec_api.h + librería openh264). "
            "Instálalo con vcpkg, define -DOPENH264_ROOT=<prefijo> o pkg-config openh264.")
    endif()
    add_library(TwinpadOpenH264::openh264 UNKNOWN IMPORTED)
    set_target_properties(TwinpadOpenH264::openh264 PROPERTIES
        IMPORTED_LOCATION "${TWINPAD_OPENH264_LIBRARY}"
        INTERFACE_INCLUDE_DIRECTORIES "${TWINPAD_OPENH264_INCLUDE_DIR}")
    set(TWINPAD_OPENH264_TARGET TwinpadOpenH264::openh264)
endif()
target_link_libraries(twinpad-client PRIVATE ${TWINPAD_OPENH264_TARGET})

# Backend por hardware (VAAPI/NVENC/QSV/AMF/VideoToolbox) vía FFmpeg. Es
# opcional: sin libavcodec el SDK compila igual y codifica con OpenH264.
set(TWINPAD_FFMPEG_TARGET "")
if(TWINPAD_CLIENT_HARDWARE_ENCODER)
    if(PkgConfig_FOUND)
        pkg_check_modules(FFMPEG QUIET IMPORTED_TARGET libavcodec libavutil libswresample)
    endif()
    if(TARGET PkgConfig::FFMPEG)
        set(TWINPAD_FFMPEG_TARGET PkgConfig::FFMPEG)
    elseif(TARGET FFmpeg::FFmpeg)
        # Paquete FFmpeg del propio host (p. ej. el prebuilt de Eden Duo).
        set(TWINPAD_FFMPEG_TARGET FFmpeg::FFmpeg)
    elseif(TARGET FFmpeg::avcodec)
        set(TWINPAD_FFMPEG_TARGET FFmpeg::avcodec)
    elseif(TWINPAD_CLIENT_HARDWARE_ENCODER)
        find_path(TWINPAD_AVCODEC_INCLUDE_DIR
            NAMES libavcodec/avcodec.h
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT
            PATH_SUFFIXES include)
        find_path(TWINPAD_AVUTIL_INCLUDE_DIR
            NAMES libavutil/avutil.h
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT
            PATH_SUFFIXES include)
        find_library(TWINPAD_AVCODEC_LIBRARY
            NAMES avcodec
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT
            PATH_SUFFIXES lib lib64)
        find_library(TWINPAD_AVUTIL_LIBRARY
            NAMES avutil
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT
            PATH_SUFFIXES lib lib64)
        find_library(TWINPAD_SWRESAMPLE_LIBRARY
            NAMES swresample
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT
            PATH_SUFFIXES lib lib64)
        if(TWINPAD_AVCODEC_INCLUDE_DIR AND TWINPAD_AVUTIL_INCLUDE_DIR
           AND TWINPAD_AVCODEC_LIBRARY AND TWINPAD_AVUTIL_LIBRARY)
            set(TWINPAD_FFMPEG_LINK_LIBRARIES "${TWINPAD_AVUTIL_LIBRARY}")
            if(TWINPAD_SWRESAMPLE_LIBRARY)
                list(INSERT TWINPAD_FFMPEG_LINK_LIBRARIES 0 "${TWINPAD_SWRESAMPLE_LIBRARY}")
            endif()
            add_library(TwinpadFFmpeg::ffmpeg UNKNOWN IMPORTED)
            set_target_properties(TwinpadFFmpeg::ffmpeg PROPERTIES
                IMPORTED_LOCATION "${TWINPAD_AVCODEC_LIBRARY}"
                INTERFACE_INCLUDE_DIRECTORIES "${TWINPAD_AVCODEC_INCLUDE_DIR};${TWINPAD_AVUTIL_INCLUDE_DIR}"
                INTERFACE_LINK_LIBRARIES "${TWINPAD_FFMPEG_LINK_LIBRARIES}")
            set(TWINPAD_FFMPEG_TARGET TwinpadFFmpeg::ffmpeg)
        endif()
    endif()
endif()
if(TWINPAD_CLIENT_HARDWARE_ENCODER AND TWINPAD_FFMPEG_TARGET)
    target_sources(twinpad-client PRIVATE src/twinpad/sdk/Video/TwinpadH264Hw.cpp)
    target_compile_definitions(twinpad-client PUBLIC TWINPAD_CLIENT_HARDWARE_ENCODER=1)
    target_link_libraries(twinpad-client PRIVATE ${TWINPAD_FFMPEG_TARGET})
else()
    target_sources(twinpad-client PRIVATE src/twinpad/sdk/Video/TwinpadH264HwStub.cpp)
    target_compile_definitions(twinpad-client PUBLIC TWINPAD_CLIENT_HARDWARE_ENCODER=0)
endif()

if(WIN32)
    target_link_libraries(twinpad-client PUBLIC ws2_32)
    if(MSVC)
        # FFmpeg estático (vcpkg `x64-windows-static`) referencia APIs del
        # sistema y libvpl para su backend QSV; sin esto el ejecutable final
        # falla al enlazar con símbolos MFX/BCrypt/IID_IMF* (CR-224).
        target_link_libraries(twinpad-client PRIVATE
            advapi32 bcrypt mfuuid ole32 strmiids user32)
        find_library(TWINPAD_VPL_LIBRARY NAMES vpl
            HINTS ${FFMPEG_ROOT} ENV FFMPEG_ROOT PATH_SUFFIXES lib)
        if(TWINPAD_VPL_LIBRARY)
            target_link_libraries(twinpad-client PRIVATE "${TWINPAD_VPL_LIBRARY}")
        endif()
    endif()
endif()

if(TWINPAD_CLIENT_BUILD_TESTS)
    enable_testing()
    add_executable(twinpad_client_test test/client_sdk_test.cpp)
    target_include_directories(twinpad_client_test PRIVATE src)
    target_link_libraries(twinpad_client_test PRIVATE twinpad-client)
    add_test(NAME twinpad_client_test COMMAND twinpad_client_test)
endif()
