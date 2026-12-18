# Bygga och installera på Pixel 7 Pro

Gäller när koden finns på plats.

## Förberedelser på datorn

1. Installera Android Studio.
2. Klona repot och öppna det i Android Studio.
3. Lägg API-nyckeln i `local.properties` (se [DATAKALLA.md](DATAKALLA.md)).

## Förberedelser på telefonen

1. **Inställningar → Om telefonen** → tryck sju gånger på **Versionsnummer**.
2. **Inställningar → System → Utvecklaralternativ** → slå på **USB-felsökning**.
3. Anslut med USB och godkänn datorn på telefonen.

## Installera

Kör direkt från Android Studio, eller bygg och installera från terminalen:

```bash
./gradlew assembleDebug
adb install -r app/build/outputs/apk/debug/app-debug.apk
```

Installera via `adb`. Google inför krav på utvecklarverifiering för appar som installeras på certifierade Android-enheter, men installation via `adb` är undantagen.

En debug-APK räcker för eget bruk. Ingen publicering eller release-signering behövs. Om appen byggs på en annan dator får den en annan debug-nyckel, och då måste den gamla avinstalleras först, vilket raderar historiken.

## Efter installation

Tillåt appen att köra i bakgrunden under **Inställningar → Appar → TrainLookUp → Batteri**, så att historiken samlas in mer regelbundet.
