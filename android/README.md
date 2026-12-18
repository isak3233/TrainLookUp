# TrainLookUp – Android

Tunn Compose-klient (MVVM, Retrofit, kotlinx.serialization) som visar det serverns API har räknat ut.

## Serveradress

Sätt `SERVER_URL` i `android/local.properties` (filen versionshanteras inte):

```
SERVER_URL=https://tag.example.se/
```

Utan värde används `http://127.0.0.1:8090/`. Ett avslutande `/` läggs till vid behov.
Klartext (http) tillåts bara mot `127.0.0.1`, `localhost` och `10.0.2.2` (emulatorns värd); allt annat kräver HTTPS.

## Bygga

Kräver JDK 17 och Android SDK (compileSdk 35); `sdk.dir` anges också i `local.properties`.

```
cd android
./gradlew :app:testDebugUnitTest   # enhetstester
./gradlew :app:assembleDebug       # app/build/outputs/apk/debug/
```
