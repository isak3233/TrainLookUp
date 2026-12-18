# Bygga och installera på Pixel 7 Pro

Servern sätts upp enligt [DRIFT.md](DRIFT.md). Appen (`applicationId` `se.trainlookup.app`, `minSdk` 34, `targetSdk` 35) byggs antingen med Android Studio eller, på Linux aarch64, med `android/build-apk.sh`.

## Serveradress

Lägg serverns adress i `android/local.properties` (versionshanteras inte):

```properties
SERVER_URL=https://tag.example.se/
```

Utan värde används `http://127.0.0.1:8090/`. Klartext (http) tillåts bara mot `127.0.0.1`, `localhost` och `10.0.2.2` (emulatorns värd). Allt annat kräver HTTPS. På Linux behövs också `sdk.dir` i samma fil om du inte använder `build-apk.sh`.

## Alternativ 1: Android Studio

1. Installera Android Studio.
2. Klona repot och öppna mappen `android/`.
3. Kör direkt mot telefonen, eller bygg i terminalen:

```bash
cd android
./gradlew :app:testDebugUnitTest   # enhetstester
./gradlew :app:assembleDebug       # app/build/outputs/apk/debug/app-debug.apk
```

Kräver JDK 17 och Android SDK (compileSdk 35).

## Alternativ 2: Linux aarch64 med `build-apk.sh`

Googles `aapt2` finns bara för x86_64, så på en arm64-server (t.ex. Oracle Linux 9) används ett eget verktygsset i `android/.toolchain/` (gitignorerad, ingenting installeras i systemet):

| Verktyg | Version |
|---|---|
| JDK | Temurin 17 |
| Android SDK | platform 35 och build-tools 35.0.0 |
| Gradle | 8.11.1 |
| `aapt2` (arm64, statisk) | från github.com/lzhiyong/android-sdk-tools (35.0.2) |

`aapt2` pekas ut med `-Pandroid.aapt2FromMavenOverride=android/.toolchain/aapt2-arm64/aapt2`. Det gör `build-apk.sh` automatiskt på aarch64, efter att ha läst in sökvägar för JDK, SDK och Gradle-cache från `env.sh`.

```bash
cd android
./build-apk.sh                       # kör testDebugUnitTest och assembleDebug
./build-apk.sh :app:assembleDebug    # valfria Gradle-uppgifter i stället
```

APK-filen hamnar i `android/app/build/outputs/apk/debug/app-debug.apk`. Vill du köra egna Gradle-kommandon: `. ./env.sh` först.

Skapa `.toolchain/` genom att lägga verktygen i mapparna som `env.sh` och `build-apk.sh` förväntar sig: `jdk-17*`, `sdk/`, `gradle-8.11.1/`, `gradle-home/` och `aapt2-arm64/aapt2`.

## Förberedelser på telefonen

1. **Inställningar → Om telefonen** → tryck sju gånger på **Versionsnummer**.
2. **Inställningar → System → Utvecklaralternativ** → slå på **USB-felsökning**.
3. Anslut med USB och godkänn datorn på telefonen.

Bygger du på en server utan USB-anslutning: kopiera `app-debug.apk` till datorn som sitter ihop med telefonen.

## Installera

```bash
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Installera via `adb`. Google inför krav på utvecklarverifiering för appar som installeras på certifierade Android-enheter, men installation via `adb` är undantagen.

En debug-APK räcker för eget bruk. Ingen publicering eller release-signering behövs. Om appen byggs på en annan dator får den en annan debug-nyckel, och då måste den gamla avinstalleras först. Historiken finns kvar på servern.
