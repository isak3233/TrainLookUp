# Källa denna fil (". ./env.sh") för att bygga på servern med verktygen i .toolchain/.
_here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export JAVA_HOME="$(ls -d "$_here"/.toolchain/jdk-17* | head -1)"
export ANDROID_HOME="$_here/.toolchain/sdk"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export GRADLE_USER_HOME="$_here/.toolchain/gradle-home"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$PATH"
