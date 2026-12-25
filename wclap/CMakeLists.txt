# Polarity SC Dark as a WCLAP, see docs/nih-plug.md in circuit-forge
cmake_minimum_required(VERSION 3.25)
project(polarity-sc-dark VERSION 0.5.4 LANGUAGES C CXX ASM)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CIRCUIT_FORGE "${CMAKE_CURRENT_LIST_DIR}/../../circuit-forge" CACHE PATH "circuit-forge checkout")
include("${CIRCUIT_FORGE}/cmake/circuit-forge-nih.cmake")

set(BUNDLE "${CMAKE_BINARY_DIR}/polarity-sc-dark.wclap")
set(RUST LIBRARY polarity_sc_dark PLUGIN "${CMAKE_CURRENT_LIST_DIR}/../plugin" FRAMEWORK "${CMAKE_CURRENT_LIST_DIR}/../framework")
add_executable(polarity-sc-dark)
if(EMSCRIPTEN)
    circuit_forge_nih_editor(polarity-sc-dark BUNDLE "${BUNDLE}" ${RUST})
else()
    circuit_forge_nih_module(polarity-sc-dark BUNDLE "${BUNDLE}" ${RUST})
endif()
