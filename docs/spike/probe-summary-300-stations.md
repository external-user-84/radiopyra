# RadioPyra engine spike – probe summary

307 stations, decoders: symphonia, ffmpeg, 6 s of audio per test, run time 87 s.

## Pass rate per decoder

| Decoder | OK | Fail | Pass rate | Median time to first audio |
|---|---|---|---|---|
| ffmpeg | 301 | 7 | 98% | 1005 ms |
| symphonia | 276 | 32 | 90% | 683 ms |

**Playable by any decoder:** 300/307 (98%). **Auto policy** (Symphonia for MP3/FLAC, FFmpeg otherwise): 299/307. **Reachable** (server answered with audio): 301/307.

## Failure reasons

| Category | ffmpeg | symphonia |
|---|---|---|
| codec-unsupported | 0 | 9 |
| connect | 0 | 1 |
| hls-unsupported | 0 | 15 |
| http-4xx | 2 | 2 |
| http-5xx | 1 | 1 |
| other | 1 | 1 |
| tls | 3 | 3 |

## Stream types (successful streams)

| Codec (FFmpeg description) | Stations |
|---|---|
| aac (HE-AAC) | 36 |
| aac (HE-AAC) [HLS] | 1 |
| aac (HE-AACv2) | 9 |
| aac (HE-AACv2) [HLS] | 2 |
| aac (LC) | 27 |
| aac (LC) ([15][0][0][0] / 0x000F) [HLS] | 7 |
| aac (LC) (mp4a / 0x6134706D) [HLS] | 1 |
| aac (LC) [HLS] | 3 |
| flac | 1 |
| mp3 (mp3float) | 201 |
| mp3 (mp3float) [HLS] | 1 |
| opus | 9 |
| vorbis | 3 |

## Protocol facts

- HTTPS final URL: 201
- Old SHOUTcast `ICY 200 OK` servers: 1
- ICY metadata offered: 268
- Reached through a playlist: 30
- HLS: 15

## Stations where decoders disagree

| Station | Content type | Result per decoder |
|---|---|---|
| Radio Zusa | application/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| Klara Jazz | audio/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| R2 Pop | audio/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| R2Rock | audio/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| Radio Onion Ring (pls) | application/x-mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 44100 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| iHeart Radio Christmas Rock | application/vnd.apple.mpegurl | ffmpeg: OK (aac (HE-AACv2), 48000 Hz, stereo, 47 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Onda Cero Ourense | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC), 48000 Hz, stereo, 136 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Dial Radio | application/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| Hai Phong FM 102.2 | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 48000 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Canal Extremadura Radio | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) (mp4a / 0x6134706D), 48000 Hz, stereo, 131 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Fréquence 3+ Sunset Lounge | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 48000 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Adroit Jazz Underground HD Opus | audio/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| Powerturk R&B Hip Hop | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 44100 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Double J | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 44100 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Hot 91.1 | application/vnd.apple.mpegurl | ffmpeg: OK (aac (HE-AAC), 44100 Hz, stereo, 65 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Kaguraadio | application/x-mpegurl | ffmpeg: OK (mp3 (mp3float), 44100 Hz, stereo, 114 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Radio 10 | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 44100 Hz, stereo)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Triple M Country | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC), 48000 Hz, stereo, 131 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| MDR NOVA | application/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| 96.3 Rock of Virginia | application/vnd.apple.mpegurl | ffmpeg: OK (aac (HE-AACv2), 48000 Hz, stereo, 48 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Rádio Antena 1 | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC), 48000 Hz, stereo, 180 kb/s)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| ABC Radio South West | application/vnd.apple.mpegurl | ffmpeg: OK (aac (LC) ([15][0][0][0] / 0x000F), 44100 Hz, mono)<br>symphonia: hls-unsupported – unsupported codec: HLS (segmented stream) |
| Royalty Free Music 24/7 - Ogg Opus - 64K Stereo | application/ogg | ffmpeg: OK (opus, 48000 Hz, stereo)<br>symphonia: codec-unsupported – unsupported codec: unsupported feature: core (codec): unsupp |
| Chaine 1 القناة الأولى | audio/mpeg | ffmpeg: OK (mp3 (mp3float), 44100 Hz, stereo, 64 kb/s)<br>symphonia: connect – cannot connect: webradio1.tda.dz:8001: connection timed out |

## Stations that failed everywhere

| Station | Origin | Reason |
|---|---|---|
| 99.1 KBUU | db:United States | http-4xx: HTTP status 401 |
| ABC 80s (Dublin) | db:Ireland | http-5xx: HTTP status 502 |
| Living Worship .Radio | db:United States | other: I/O error: Istniejące połączenie zostało gwałtownie zamknięte przez zdalnego hosta. (os er |
| OUi Radio | db:Mauritius | tls: TLS error: invalid peer certificate: UnknownIssuer |
| GachiBass Radio | db:Russia | tls: TLS error: received fatal alert: AccessDenied |
| FM Rainbow Visakhapatnam | db:India | http-4xx: HTTP status 404 |
| emap.fm | db:Austria | tls: TLS error: invalid peer certificate: UnknownIssuer |
