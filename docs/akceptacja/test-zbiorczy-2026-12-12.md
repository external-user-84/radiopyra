# RadioPyra engine spike – probe summary

320 stations, decoders: ffmpeg-lib, 6 s of audio per test, run time 76 s.

## Pass rate per decoder

| Decoder | OK | Fail | Pass rate | Median time to first audio |
|---|---|---|---|---|
| ffmpeg-lib | 304 | 16 | 95% | 1068 ms |

**Playable by any decoder:** 304/320 (95%). **Auto policy** (Symphonia for MP3/FLAC, FFmpeg otherwise): 304/320. **Reachable** (server answered with audio): 305/320.

## Failure reasons

| Category | ffmpeg-lib |
|---|---|
| codec-unsupported | 1 |
| connect | 1 |
| http-4xx | 6 |
| not-audio | 1 |
| timeout | 4 |
| tls | 3 |

## Stream types (successful streams)

| Codec (FFmpeg description) | Stations |
|---|---|
| aac, 32000 Hz, 2 ch, 86 kb/s | 1 |
| aac, 44100 Hz, 2 ch | 1 |
| aac, 44100 Hz, 2 ch, 126 kb/s | 2 |
| aac, 44100 Hz, 2 ch, 127 kb/s | 3 |
| aac, 44100 Hz, 2 ch, 128 kb/s | 5 |
| aac, 44100 Hz, 2 ch, 129 kb/s | 3 |
| aac, 44100 Hz, 2 ch, 130 kb/s | 2 |
| aac, 44100 Hz, 2 ch, 190 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 192 kb/s | 3 |
| aac, 44100 Hz, 2 ch, 197 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 24 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 31 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 32 kb/s | 5 |
| aac, 44100 Hz, 2 ch, 47 kb/s | 6 |
| aac, 44100 Hz, 2 ch, 48 kb/s | 6 |
| aac, 44100 Hz, 2 ch, 49 kb/s | 2 |
| aac, 44100 Hz, 2 ch, 56 kb/s | 2 |
| aac, 44100 Hz, 2 ch, 62 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 63 kb/s | 9 |
| aac, 44100 Hz, 2 ch, 64 kb/s | 6 |
| aac, 44100 Hz, 2 ch, 65 kb/s | 4 |
| aac, 44100 Hz, 2 ch, 79 kb/s | 1 |
| aac, 44100 Hz, 2 ch, 95 kb/s | 2 |
| aac, 44100 Hz, 2 ch, 96 kb/s | 1 |
| aac, 48000 Hz, 2 ch | 3 |
| aac, 48000 Hz, 2 ch, 127 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 128 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 189 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 191 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 194 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 195 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 254 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 31 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 47 kb/s | 3 |
| aac, 48000 Hz, 2 ch, 48 kb/s | 2 |
| aac, 48000 Hz, 2 ch, 63 kb/s | 1 |
| aac, 48000 Hz, 2 ch, 95 kb/s | 2 |
| aac, 48000 Hz, 2 ch, 96 kb/s | 2 |
| aac, 88200 Hz, 2 ch, 95 kb/s | 1 |
| mp3float, 22050 Hz, 1 ch, 48 kb/s | 2 |
| mp3float, 22050 Hz, 2 ch, 48 kb/s | 1 |
| mp3float, 22050 Hz, 2 ch, 64 kb/s | 3 |
| mp3float, 24000 Hz, 2 ch, 56 kb/s | 1 |
| mp3float, 32000 Hz, 2 ch, 96 kb/s | 3 |
| mp3float, 44100 Hz, 1 ch, 64 kb/s | 1 |
| mp3float, 44100 Hz, 2 ch, 112 kb/s | 1 |
| mp3float, 44100 Hz, 2 ch, 128 kb/s | 107 |
| mp3float, 44100 Hz, 2 ch, 134 kb/s | 1 |
| mp3float, 44100 Hz, 2 ch, 160 kb/s | 3 |
| mp3float, 44100 Hz, 2 ch, 161 kb/s | 1 |
| mp3float, 44100 Hz, 2 ch, 192 kb/s | 34 |
| mp3float, 44100 Hz, 2 ch, 256 kb/s | 4 |
| mp3float, 44100 Hz, 2 ch, 32 kb/s | 2 |
| mp3float, 44100 Hz, 2 ch, 320 kb/s | 13 |
| mp3float, 44100 Hz, 2 ch, 48 kb/s | 1 |
| mp3float, 44100 Hz, 2 ch, 64 kb/s | 5 |
| mp3float, 44100 Hz, 2 ch, 96 kb/s | 9 |
| mp3float, 48000 Hz, 2 ch, 128 kb/s | 8 |
| mp3float, 48000 Hz, 2 ch, 192 kb/s | 2 |
| mp3float, 48000 Hz, 2 ch, 256 kb/s | 2 |
| mp3float, 48000 Hz, 2 ch, 320 kb/s | 2 |
| mp3float, 48000 Hz, 2 ch, 64 kb/s | 6 |
| vorbis, 44100 Hz, 2 ch, 48 kb/s | 1 |

## Protocol facts

- HTTPS final URL: 221
- Old SHOUTcast `ICY 200 OK` servers: 1
- ICY metadata offered: 288
- Reached through a playlist: 36
- HLS: 13

## Stations where decoders disagree

| Station | Content type | Result per decoder |
|---|---|---|

## Stations that failed everywhere

| Station | Origin | Reason |
|---|---|---|
| CFGX 99.9 Sarnia, ON | db:CA | http-4xx: HTTP status 403 |
| iFM Baguio | db:PH | http-4xx: HTTP status 404 |
| 徐州交通广播 | db:CN | connect: cannot connect: stream3.huaihai.tv:80: connection timed out |
| Vida 89.7 FM | db:MX | http-4xx: HTTP status 401 |
| Radio Star Réunion | db:RE | http-4xx: HTTP status 404 |
| 榆林综合广播 | db:CN | timeout: unrecognised stream format: Immediate exit requested |
| 铜山综合广播 徐州经典音乐FM942 | db:CN | codec-unsupported: unrecognised stream format: timed out |
| 习水综合广播 | db:CN | tls: TLS error: Próba połączenia nie powiodła się, ponieważ połączona strona nie odpowiedziała  |
| 北部湾之声 The Voice of Beibu Gulf | db:CN | timeout: no decodable audio track |
| 项城广播-国风国潮105.9 | db:CN | timeout: I/O error: Próba połączenia nie powiodła się, ponieważ połączona strona nie odpowiedziała  |
| 98.7 Frank FM | db:US | timeout: unrecognised stream format: Immediate exit requested |
| o0o0.online | db:RU | tls: TLS error: received fatal alert: AccessDenied |
| La J Mexicana - 970 AM - XEJ-AM - Grupo Audiorama Comunicaciones - Ciudad Juárez, Chihuahua | db:MX | http-4xx: HTTP status 404 |
| Radyo Bi̇tli̇s Eren | db:TR | not-audio: server returned text/html, not audio |
| WJST Jet Set Radio | db:US | http-4xx: HTTP status 404 |
| Radio Mais FM Santa Rosa - Santo Cristo | db:BR | tls: TLS error: received fatal alert: AccessDenied |
