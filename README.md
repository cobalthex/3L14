# 3L14
A game in development

## Building
1. `cargo update`
2. Install the SDL3 development library for your platform (on Windows, configure vcpkg so Cargo can find it). Place the SDL3 runtime DLL in `3rdparty/sdl/<arch>` so the build script can copy it beside the executable.
