#!/bin/sh
# The app's JVM unit tests (the link client). Usage: scripts/test.sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ -z "${JAVA_HOME:-}" ] || ! "$JAVA_HOME/bin/java" -version 2>&1 | grep -q 'version "17'; then JAVA_HOME=$(/usr/libexec/java_home -v 17); fi
ANDROID_HOME=${ANDROID_HOME:-$HOME/Library/Android/sdk}
export JAVA_HOME ANDROID_HOME ANDROID_SDK_ROOT=$ANDROID_HOME
cd "$ROOT"
exec ./gradlew --no-daemon --offline :app:testDebugUnitTest "$@"
