# コード署名ポリシー

ファイルにはまだ署名がありません。このポリシーは、SignPath Foundationがプロジェクトを承認した時点から適用されます。

無料のコード署名は[SignPath.io](https://about.signpath.io/)が、証明書は[SignPath Foundation](https://signpath.org/)が提供します。

## 署名の対象

* プロジェクトのリリースページで公開している、Windows用アプリ`radiopyra.exe`とWindows用インストーラー`RadioPyra-<バージョン>-setup.exe`。
* 署名を申請するのは、このリポジトリの公開ソースコードから、プロジェクトのGitHub Actionsワークフロー（`.github/workflows/release.yml`）でビルドしたファイルだけです。FFmpegは同じワークフローでソースコードからビルドし、`radiopyra.exe`に組み込まれます。インストーラーに含まれるアンインストーラーにも署名します。

## チームと役割

* コミッターとレビュアー: [Jakub Górnyとコントリビューター](https://github.com/external-user-84/radiopyra/graphs/contributors)。
* 承認者（SignPathで署名の申請を1件ずつ承認します）: Jakub Górny（[external-user-84](https://github.com/external-user-84)）。

チームの全員が、GitHubとSignPathで多要素認証を使っています。

## プライバシーポリシー

このアプリは、ユーザー、またはアプリをインストールもしくは運用する人が明示的に求めた場合を除き、ネットワーク上のほかのシステムに情報を送信しません。具体的には、RadioPyraは次のように動作します:

* ユーザーが選んで再生するラジオ局に接続します。
* `radiopyra.com`、または応答がないときはGitHubで、ラジオ局データベースをダウンロードし、アプリの更新を確認します（それぞれ設定でオフにできます）。アプリの更新は、ユーザーが「今すぐ更新」をクリックした場合にのみ、GitHub Releasesからダウンロードしてインストールします。
* 再生中の曲のジャケット画像をMusicBrainzとCover Art Archiveで検索します（ラジオ局が配信している曲名を送信します）。画像はジャケット表示とシステムのメディアパネルに使います。設定でオフにできます。
* ユーザーがラジオ局の詳細を開いたときに、ラジオ局データベースにあるアドレスから、その局のロゴをダウンロードします（ジャケット画像と同じ設定です）。
* テレメトリー、統計、インストールの識別子、聴取に関するデータは送信せず、Radio-Browserにも何も報告しません。

すべてのリクエストに付くUser-Agentに含まれるのは、アプリ名、バージョン、プロジェクトのアドレスだけです。
