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

find_package(PkgConfig REQUIRED)
pkg_check_modules(OPENH264 REQUIRED IMPORTED_TARGET openh264)
target_link_libraries(twinpad-client PRIVATE PkgConfig::OPENH264)

# Backend por hardware (VAAPI/NVENC/QSV/AMF/VideoToolbox) vía FFmpeg. Es
# opcional: sin libavcodec el SDK compila igual y codifica con OpenH264.
if(TWINPAD_CLIENT_HARDWARE_ENCODER)
    pkg_check_modules(FFMPEG IMPORTED_TARGET libavcodec libavutil)
endif()
if(TWINPAD_CLIENT_HARDWARE_ENCODER AND FFMPEG_FOUND)
    target_sources(twinpad-client PRIVATE src/twinpad/sdk/Video/TwinpadH264Hw.cpp)
    target_compile_definitions(twinpad-client PUBLIC TWINPAD_CLIENT_HARDWARE_ENCODER=1)
    target_link_libraries(twinpad-client PRIVATE PkgConfig::FFMPEG)
else()
    target_sources(twinpad-client PRIVATE src/twinpad/sdk/Video/TwinpadH264HwStub.cpp)
    target_compile_definitions(twinpad-client PUBLIC TWINPAD_CLIENT_HARDWARE_ENCODER=0)
endif()

if(WIN32)
    target_link_libraries(twinpad-client PUBLIC ws2_32)
endif()

if(TWINPAD_CLIENT_BUILD_TESTS)
    enable_testing()
    add_executable(twinpad_client_test test/client_sdk_test.cpp)
    target_include_directories(twinpad_client_test PRIVATE src)
    target_link_libraries(twinpad_client_test PRIVATE twinpad-client)
    add_test(NAME twinpad_client_test COMMAND twinpad_client_test)
endif()
