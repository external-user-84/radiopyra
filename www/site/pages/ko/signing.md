# 코드 서명 정책

파일에는 아직 서명이 없습니다. 이 정책은 SignPath Foundation이 프로젝트를 승인하는 즉시 적용됩니다.

무료 코드 서명은 [SignPath.io](https://about.signpath.io/)에서, 인증서는 [SignPath Foundation](https://signpath.org/)에서 제공합니다.

## 서명 대상

* 프로젝트의 릴리스 페이지에 게시되는 Windows용 프로그램 `radiopyra.exe`와 Windows용 설치 프로그램 `RadioPyra-<버전>-setup.exe`.
* 이 저장소의 공개 소스 코드로 프로젝트의 GitHub Actions 워크플로(`.github/workflows/release.yml`)가 빌드한 파일만 서명을 신청합니다. FFmpeg는 같은 워크플로에서 소스 코드로 빌드되어 `radiopyra.exe`에 포함됩니다. 설치 프로그램 안에 있는 제거 프로그램에도 서명합니다.

## 팀과 역할

* 커미터 및 검토자: [Jakub Górny 및 기여자](https://github.com/external-user-84/radiopyra/graphs/contributors).
* 승인자(SignPath에서 서명 요청을 하나하나 승인): Jakub Górny([external-user-84](https://github.com/external-user-84)).

모든 팀원은 GitHub와 SignPath에서 다단계 인증을 사용합니다.

## 개인정보 처리방침

이 프로그램은 사용자나 프로그램을 설치 또는 운영하는 사람이 명시적으로 요청하지 않는 한 네트워크로 연결된 다른 시스템에 어떠한 정보도 전송하지 않습니다. 구체적으로 RadioPyra는 다음과 같이 작동합니다:

* 사용자가 재생하려고 선택한 라디오 방송국에 연결합니다.
* `radiopyra.com`에서, 응답이 없으면 GitHub에서 방송국 데이터베이스를 다운로드하고 프로그램 업데이트를 확인합니다(각각 설정에서 끌 수 있음). 프로그램 업데이트는 사용자가 ‘지금 업데이트’를 클릭한 경우에만 GitHub Releases에서 다운로드하여 설치합니다.
* 재생 중인 곡의 앨범 커버를 MusicBrainz와 Cover Art Archive에서 찾아(방송국이 내보내는 곡 제목을 전송함) 커버 보기와 시스템 미디어 패널에 표시합니다. 이 기능은 설정에서 끌 수 있습니다.
* 사용자가 방송국 세부 정보를 열면 방송국 데이터베이스에 있는 주소에서 해당 방송국의 로고를 다운로드합니다(앨범 커버와 같은 설정).
* 원격 분석 데이터, 통계, 설치 식별자, 청취 데이터를 전송하지 않으며 Radio-Browser에도 아무것도 보고하지 않습니다.

모든 요청에 포함되는 User-Agent에는 프로그램 이름, 버전, 프로젝트 주소만 들어 있습니다.
