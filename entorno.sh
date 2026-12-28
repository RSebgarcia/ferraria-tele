# Dónde están las herramientas de Android (en D:)
B=D:/08_Apps/Android
export ANDROID_HOME=$B/sdk ANDROID_NDK=$B/ndk/r30 ANDROID_NDK_HOME=$B/ndk/r30 JAVA_HOME=$B/jdk/21
L=$B/ndk/r30/toolchains/llvm/prebuilt/windows-x86_64/bin
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER=$L/armv7a-linux-androideabi26-clang.cmd
export CC_armv7_linux_androideabi=$L/armv7a-linux-androideabi26-clang.cmd CXX_armv7_linux_androideabi=$L/armv7a-linux-androideabi26-clang++.cmd AR_armv7_linux_androideabi=$L/llvm-ar.exe
export PATH="$PATH:$HOME/.cargo/bin" CARGO_TARGET_DIR=D:/02_Proyectos/ferraria-tele/target
