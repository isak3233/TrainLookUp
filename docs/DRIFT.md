# Drift

Servern körs med Docker Compose tillsammans med Caddy, som ordnar HTTPS automatiskt. Android blockerar okrypterad HTTP som standard, så HTTPS behövs.

Filerna som beskrivs här skapas när servern byggs.

## Krav

- En server med Docker och Docker Compose.
- En domän eller subdomän vars DNS pekar på servern.
- Port 80 och 443 öppna. Kör servern redan en reverse proxy, använd den i stället för Caddy.

## Tjänster

| Tjänst | Beskrivning |
|---|---|
| `server` | Rust-servern, byggd med en Dockerfile i flera steg. Porten publiceras inte utåt. |
| `caddy` | Tar emot HTTPS och skickar vidare till `server`. |

Volymer: en för SQLite-databasen och en för Caddys certifikat.

## Konfiguration

En `.env`-fil på servern, som aldrig committas. Repot får en `.env.example`:

```properties
TRAFIKVERKET_API_KEY=din_nyckel
DOMAIN=tag.example.se
DATABASE_URL=sqlite:///data/trainlookup.db
```

## Starta och uppdatera

```bash
git pull
docker compose up -d --build
docker compose logs -f server
```

Kontrollera att `https://din-domän/api/health` visar en färsk insamlingstid.

## Säkerhetskopiering

Kopiera inte databasfilen medan servern skriver till den, eftersom kopian kan bli trasig. Använd `sqlite3 trainlookup.db ".backup backup.db"`, eller stoppa `server` medan filen kopieras.

## Avbrott

Är servern nere samlas ingen data in, och det blir luckor i historiken. Sätt `restart: unless-stopped` så att tjänsterna startar igen efter omstart.
