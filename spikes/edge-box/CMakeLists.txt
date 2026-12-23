cmake_minimum_required(VERSION 3.28)
project(edge_box LANGUAGES C CXX)
set(CMAKE_CXX_STANDARD 20)
find_package(Qt6 6.12 REQUIRED COMPONENTS DBus Gui WaylandClient)
find_package(LayerShellQt REQUIRED)
find_package(PlasmaWaylandProtocols REQUIRED)

add_executable(box box.cpp)
qt_generate_wayland_protocol_client_sources(box FILES ${PLASMA_WAYLAND_PROTOCOLS_DIR}/kde-screen-edge-v1.xml)
target_link_libraries(box PRIVATE Qt6::Gui Qt6::WaylandClient LayerShellQt::Interface)

add_executable(probe probe.cpp)
qt_generate_wayland_protocol_client_sources(probe FILES ${PLASMA_WAYLAND_PROTOCOLS_DIR}/fake-input.xml)
target_link_libraries(probe PRIVATE Qt6::DBus Qt6::Gui Qt6::WaylandClient)
