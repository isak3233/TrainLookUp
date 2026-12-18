# Test fixtures

The `trafikverket_sample_*.json` files are **fabricated** from the documented schema
(`TrainAnnouncement` 1.9 and `TrainStationMessage` 1.0). Train numbers, times and messages are invented.

The `trafikverket_real_*.json` files are real Trafikverket responses captured on 2026-12-18 and contain no API key.

- `trafikverket_real_trainannouncement_2026-12-18.json` contains Mälartåg announcements at Nkc and Nr for December 15–19.
- `trafikverket_real_messages_2026-12-18.json` contains OperativeEvent and TrainStationMessage results.

## Fabricated scenarios
captures here once an API key is available and the response shape has been verified.

- `trafikverket_sample_1.json`: one poll. Contains a canceled pair (1232 Nkc->Nr, 1233 Nr->Nkc),
  a 30 minute delayed train (1234), a departed train (1236), normal trains, two trains that
  do not pass both stations (9001, 9002, must be ignored) and one active TrainStationMessage (published once per station) (started 2026-12-01, so it is active for both fake and real clocks).
- `trafikverket_sample_2_writeup.json`: the same poll one minute later where the estimate for
  1234 has been written up from 07:00 to 07:10 (local time).
