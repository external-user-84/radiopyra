# RadioPyra engine spike – probe summary

307 stations, decoders: ffmpeg, ffmpeg-lib, 6 s of audio per test, run time 94 s.

## Pass rate per decoder

| Decoder | OK | Fail | Pass rate | Median time to first audio |
|---|---|---|---|---|
| ffmpeg | 304 | 4 | 99% | 941 ms |
| ffmpeg-lib | 303 | 5 | 98% | 924 ms |

**Playable by any decoder:** 303/307 (99%). **Auto policy** (Symphonia for MP3/FLAC, FFmpeg otherwise): 101/307. **Reachable** (server answered with audio): 303/307.

## Failure reasons

| Category | ffmpeg | ffmpeg-lib |
|---|---|---|
| http-4xx | 2 | 2 |
| http-5xx | 1 | 1 |
| other | 0 | 1 |
| tls | 1 | 1 |

## Stream types (successful streams)

| Codec (FFmpeg description) | Stations |
|---|---|
| aac (HE-AAC) | 37 |
| aac (HE-AAC) [HLS] | 1 |
| aac (HE-AACv2) | 9 |
| aac (HE-AACv2) [HLS] | 2 |
| aac (LC) | 28 |
| aac (LC) ([15][0][0][0] / 0x000F) [HLS] | 7 |
| aac (LC) (mp4a / 0x6134706D) [HLS] | 1 |
| aac (LC) [HLS] | 3 |
| flac | 1 |
| mp3 (mp3float) | 202 |
| mp3 (mp3float) [HLS] | 1 |
| opus | 9 |
| vorbis | 3 |

## Protocol facts

- HTTPS final URL: 204
- Old SHOUTcast `ICY 200 OK` servers: 1
- ICY metadata offered: 271
- Reached through a playlist: 30
- HLS: 15

## Stations where decoders disagree

| Station | Content type | Result per decoder |
|---|---|---|
| Living Worship .Radio | audio/aacp | ffmpeg: OK (aac (LC), 48000 Hz, stereo, 128 kb/s)<br>ffmpeg-lib: other – malformed response: connection closed before headers |

## Stations that failed everywhere

| Station | Origin | Reason |
|---|---|---|
| 99.1 KBUU | db:United States | http-4xx: HTTP status 401 |
| ABC 80s (Dublin) | db:Ireland | http-5xx: HTTP status 502 |
| GachiBass Radio | db:Russia | tls: TLS error: received fatal alert: AccessDenied |
| FM Rainbow Visakhapatnam | db:India | http-4xx: HTTP status 404 |
