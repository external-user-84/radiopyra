# Code signing policy

[Wersja polska](CODE_SIGNING_POLICY.pl.md)

Files are not signed yet: this policy applies as soon as SignPath Foundation
has accepted the project.

Free code signing provided by [SignPath.io](https://about.signpath.io/),
certificate by [SignPath Foundation](https://signpath.org/).

## What is signed

* The Windows program `radiopyra.exe` and the Windows installer
  `RadioPyra-<version>-setup.exe` published on the project's release page.
* Only files built by the project's GitHub Actions workflow
  (`.github/workflows/release.yml`) from the public source code in this
  repository are submitted for signing. FFmpeg is built from its source code in the
  same workflow and is a part of `radiopyra.exe`. The uninstaller inside the
  installer is signed as well.

## Team and roles

* Committers and reviewers: [Jakub Górny and contributors](https://github.com/external-user-84/radiopyra/graphs/contributors).
* Approvers (approve each signing request in SignPath): Jakub Górny
  ([external-user-84](https://github.com/external-user-84)).

All team members use multi-factor authentication for GitHub and SignPath.

## Privacy policy

This program will not transfer any information to other networked systems
unless specifically requested by the user or the person installing or
operating it. In particular, RadioPyra:

* connects to the radio station the user chooses to play;
* downloads the station database and checks for program updates at
  `radiopyra.com`, or at GitHub when that site does not answer (each can be
  turned off in the options); a program update is downloaded from GitHub
  Releases and installed only after the user clicks "Update now";
* looks up the cover of the song that is playing at MusicBrainz and the
  Cover Art Archive (sending the song title the station broadcasts), for
  the cover view and the system's media panel; this can be turned off in
  the options;
* downloads a station's logo from the address in the station database
  when the user opens that station's details (same option as covers);
* sends no telemetry, statistics, installation identifiers or listening
  data, and reports nothing to Radio-Browser.

The User-Agent sent with every request contains only the program name,
version and the project's address.
