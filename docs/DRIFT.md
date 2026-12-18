# Drift

Servern körs som en vanlig bakgrundsprocess med `./run.sh`, utan Docker. Den lyssnar bara på `127.0.0.1:8090`. Android blockerar okrypterad HTTP som standard, så HTTPS behövs för användning utanför datorn. Det ordnas av Caddy på värden (se nedan).

## Krav

- Linux med Rust (`cargo`, i `~/.cargo/bin`) och `curl`.
- För publik åtkomst: en domän vars DNS pekar på servern, och en Caddy som ägaren redan kör.

## Konfiguration

En `.env`-fil i repots rotmapp, som aldrig committas. Kopiera mallen och fyll i nyckeln:

```bash
cp .env.example .env
```

| Variabel | Standard |
|---|---|
| `TRAFIKVERKET_API_KEY` | (tom: servern startar men samlar inte in) |
| `DATABASE_URL` | `sqlite://data/trainlookup.db` |
| `BIND_ADDR` | `127.0.0.1:8090` |
| `OPERATOR` | `Mälartåg` |
| `FETCH_INTERVAL_SECS` | `60` |
| `TRUST_FORWARDED_FOR` | `true` (säkert bara bakom Caddy på samma maskin) |
| `TRAFIKVERKET_URL` | Trafikverkets standardadress |

Beskrivning av varje variabel finns i [SERVER.md](SERVER.md).

## Starta och uppdatera

```bash
./run.sh start     # bygger (cargo build --release) och startar i bakgrunden
./run.sh stop
./run.sh restart   # använd efter git pull eller ändrad .env
./run.sh status    # processens pid och svaret från /api/health
```

Efter `git pull`: `./run.sh restart`. Kontrollera att `status` visar `"status":"ok"` och en färsk `lastSuccessfulFetch`.

Loggen finns i `data/server.log` och pid i `data/server.pid`. Databasen ligger i `data/` (hela mappen är gitignorerad).

## Publik HTTPS med Caddy

Servern ändrar inte systemets Caddy. Ägaren lägger till ett block i systemets Caddyfile och laddar om Caddy:

```
tag.example.se {
    reverse_proxy 127.0.0.1:8090
}
```

Caddy sätter `X-Forwarded-For`, och servern använder den för rate limit per klient (se [SERVER.md](SERVER.md)). Port 8090 får därför inte exponeras direkt utåt.

## Säkerhetskopiering

Kopiera inte databasfilen medan servern skriver till den, eftersom kopian kan bli trasig. Använd `sqlite3` (kommandoradsverktyget, installeras separat):

```bash
sqlite3 data/trainlookup.db ".backup backup.db"
```

Eller stoppa servern med `./run.sh stop` medan filen kopieras.

## Avbrott

Servern överlever **inte** en omstart av maskinen: den startas inte om automatiskt. Efter en omstart, kör `./run.sh start`. Är servern nere samlas ingen data in och det blir luckor i historiken (vid start hämtas dock upp till ca 4 dygn bakåt om databasen är tom). Dör processen av något annat skäl syns det i `data/server.log`.
