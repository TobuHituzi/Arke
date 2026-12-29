# 更新履歴

`.changeset/` のファイルから `cargo xtask version` で生成されます。英語版は [CHANGELOG.md](CHANGELOG.md) です。

## 0.15.2.1

### 変更

- 本家 v0.15.2 の変更・修正を取り込みました。ごみ箱の選択・列幅の自動調整・項目設定への追従と検索語の強調、タグ一覧の「すべて表示」のコンピューター全体検索、狭い分割ペインでも消えない Type 列、折りたたんだサイドバーの再展開、サイドバー・タブとペイン・右クリックメニュー・表示とアイコン・プレビュー・検索・ファイル操作とアーカイブ・ネットワーク場所・キーボード・設定と更新まわりの多数の修正を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブとページの構成に合わせました（両立案）。ごみ箱の選択・列・メニューはペイン列の中で働き（元の場所列はペイン列が狭いときは従来どおり隠れます）、タブ帯のホイール切替や選択していないペインのグレーアウトも維持します
- 本家のタイトルバーのタブ、サイドバーの縦タブ向けの変更は、フォークのペイン親・ペイン内複数タブの形と競合するため適用していません

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、選択していないペインのグレーアウト、両ペイン横断の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.15.2.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.15.2 (2026-12-28)

### 使い方が変わった点

- `変更` ごみ箱での選択がフォルダーと同じになりました。押すとすぐに選択され、Shift／Ctrl＋矢印キーで範囲選択または移動のみを行い、Ctrlを押しながら矩形をドラッグすると触れた項目の選択が反転します
- `変更` ごみ箱では、2つの列の間の線をダブルクリックするとフォルダーのように列が内容に合わさり、Ctrl＋テンキーの＋ですべての列が合わさります
- `変更` ごみ箱は、フォルダーと同様に、チェックボックス、行密度、隠しファイル拡張子、ポインティングによる選択といった項目の設定に従い、名前の中から検索された単語にマークを付けます
- `変更` タグ一覧の「すべて表示」は、表示されているフォルダーの直下だけでなく、コンピュータ上のあらゆる場所にあるそのタグを持つものを探し出し、接続されていないドライブにあるものなど、現時点で見つからないものがいくつあるかを表示します <!-- issues: 312, 2898 -->
- `変更` Type列は狭い分割ペインでも消えなくなりました。他の列の後ろに回り、右へスクロールすると見えます <!-- issues: 3010 -->
- `変更` 折りたたんだサイドバーは、ポインターをその上に置くと再び開くようになりました。設定で、ウィンドウの左端に置いたときだけにできます <!-- issues: 1533, 2827 -->

### サイドバーとホーム

- `修正` サブフォルダーが非常に多いフォルダーでも、サイドバーに最初の一部だけでなくすべてが表示され、開くのも早くなりました
- `修正` 名前ではなく長いデバイスパスが表示される一部のスマートフォンを修正 <!-- issues: 2956 -->
- `修正` 折りたたんだサイドバーにはネットワーク場所も表示され、それぞれ名前の最初の2文字が付きます <!-- issues: 2884 -->
- `修正` サイドバーの行は、ウィンドウが高くなって完全に視界に入った後も、暗いままではなくなる

### タブ・ペイン・ウィンドウ

- `修正` ウィンドウで閉じたタブは、最新のものに限らずすべて開き直せる
- `修正` 固定タブのあるウィンドウを別のウィンドウより先に閉じると固定タブが失われる問題を修正 <!-- issues: 2953 -->
- `修正` 固定タブの名前は、他のタブの名前と同じ大きさです <!-- issues: 3024 -->
- `修正` タブを横へドラッグしている間に表示される位置が、プレビューペインやもう一方の側の一部を覆う問題を修正 <!-- issues: 3097 -->
- `修正` ポインターがタブのすぐ上または下にあるとき、マウスホイールで上部のタブをスクロールできない問題を修正

### 右クリックメニュー

- `修正` ごみ箱内のアイテムのメニューは、フォルダーと同様に動作します。右ボタンを離すと開き、開いている間は背後のリストがキーボードに反応しません
- `修正` Bandizipなど別プログラムからピン留めしたサブメニューのコマンドが実行できない問題を修正 <!-- issues: 2921, 2951 -->
- `修正` メニューの並び順をカスタマイズする際、開いているグループや「その他のオプション」をもう一度クリックすると閉じます
- `修正` メニューの並び順をカスタマイズする際、もう一方のペインの項目など、一緒に移動する項目が、消えずにすべてポインタに従って移動する
- `修正` 右クリックメニューに追加された「完全に削除」などWindows自体のコマンドが、「未実装」と言わずに動作します <!-- issues: 3000 -->
- `修正` スロバキア語で、棚が警察と呼ばれなくなりました <!-- issues: 3058 -->
- `修正` 「photos.zipに追加」や「photos.7zに追加」のように、作成するファイルの種類だけが異なる一つのプログラムのコマンドは、それぞれメインメニューにピン留めできる <!-- issues: 3054 -->
- `修正` アンチウイルスなど、他のすべてのコマンドより後に応答するアプリのサブメニューからピン留めされたコマンドがメインメニューに表示される <!-- issues: 3054 -->

### 表示・アイコン・外観

- `修正` 数千の項目があるフォルダーでも、選択のサイズと種類が表示されます
- `修正` タグにポインタを置いた状態でフォルダーを開いた後、色が薄くなったままになる問題を修正 <!-- issues: 2934 -->
- `修正` チェックボックスとフォルダーを展開する矢印がクリックしやすくなりました。行の全高と、その横の余白も判定に含まれます
- `修正` パスバーとそのボタンがある行が、一部のウィンドウやサイドバーの幅で絶えずちらつくことがなくなりました。これは125%などの倍率で発生していました <!-- issues: 3042 -->

### プレビュー

- `修正` 長いMarkdownファイルのプレビューには、冒頭部分だけでなく全体とすべての画像が表示されます
- `修正` アーカイブ内の長いテキストファイルのプレビューが途中で止まる問題を修正 <!-- issues: 2940 -->
- `修正` 長いテキストファイルの末尾へジャンプした後、プレビューに空白が残る問題を修正
- `修正` 別のカメラフォーマットから変換したDNG写真には、サムネイルとプレビューが表示される <!-- issues: 2980 -->
- `修正` 背景が透明なJPEG XL画像のサムネイルやプレビューが、黒くならない <!-- issues: 3014 -->

### 検索

- `修正` ファイル内の検索では、大容量のテキストファイルやドキュメント、長いPDFの末尾ページが除外されなくなり、検索できなかったファイル数が表示されるようになりました
- `修正` 「Code」種類フィルターで、ノートブック、プロジェクトファイル、ビルドファイルをはじめ、さらに多くの種類のソースファイルやスクリプトファイルが見つかるようになりました <!-- issues: 2969 -->
- `修正` ファイル内容の検索で、より多くのPDFのテキストが見つかるようになりました（フォントの文字がコピー・検索用の表にだけあるPDFも含みます） <!-- issues: 2970 -->

### ファイル操作とアーカイブ

- `修正` 元に戻すは、Arkeを起動してからの最初のファイル操作まで遡ります
- `修正` 非常に大きなクラウドフォルダー内のすべてのファイルに同期ステータスが表示され、大規模なクラウドフォルダーは最新の状態に保つ手間が少なくて済みます
- `修正` 別の操作が同時に始まったときに、展開や貼り付けが「パスが見つかりません」で時々失敗しなくなりました
- `修正` ごみ箱の項目にマウスを置くと、種類・サイズ・削除日時・元の場所が表示されます。詳細表示でも同様です
- `修正` 項目が非常に多いごみ箱はバックグラウンドで並べ替えられるため、一覧表示中や別の列を選んだときもウィンドウが応答し続けます
- `修正` リストの端を越えて固定された選択ボックスは、マウスを動かさなくてもスクロールし続ける <!-- issues: 2995 -->
- `修正` 長いファイル名がプロパティウィンドウの閉じるボタンを押し出さなくなりました <!-- issues: 2993 -->
- `修正` 「Arkeでフォルダーを開く」をオンにすると、他のプログラムのドライブ上でエクスプローラーで開いたフォルダーも、Arkeがそのドライブを読み込めない場合にエクスプローラーに残ったままになります
- `修正` 非常に大量のファイルのコピー・移動・削除・元に戻す操作が、長く待たずに始まります
- `修正` プロパティのディスク上のサイズは、Windowsの`compact /exe`やCompactGUIなどのアプリで圧縮されたファイルを、実際に占める容量として数えます
- `修正` 「フォルダーをArkeで開く」が有効なとき、エクスプローラーでスマートフォンのフォルダーを開いても、毎回ウィンドウが増えなくなりました <!-- issues: 3004 -->
- `修正` qBittorrentなど新しいウィンドウを求めるプログラムの「含んでいるフォルダーを開く」で、ファイルが再び選択されるようになりました <!-- issues: 3060 -->
- `修正` 複数のウィンドウが開いているとき、フォルダーに表示されたファイルは、別のウィンドウではなくそのフォルダーを開いたウィンドウで選択されます <!-- issues: 3065 -->
- `修正` 最近使ったフォルダーは、お気に入りやタブと同様に、Arkeで名前変更または移動したフォルダーを辿ります <!-- issues: 3045 -->
- `修正` Googleドライブなどのクラウドプログラムが提供するドライブからフォルダーをコピーしても、「パラメータが正しくありません」で失敗しなくなった
- `修正` 読み取れないディスクでは、「フォーマット」のエラーページの代わりにエクスプローラーを提案します。空のディスクなら書き込みに使えます <!-- issues: 3078 -->
- `修正` 一部のファイルシュレッダーのように短い（8.3）名前を使うプログラムで削除されたファイルは、すぐに一覧から消えます <!-- issues: 3068 -->
- `修正` 他のプログラムの「フォルダーに表示」は、Arkeを先に起動する必要がある場合でもファイルを選択します <!-- issues: 3060 -->

### ネットワーク場所

- `修正` FTPサーバー上の非常に大きなフォルダーが丸ごと一覧されます
- `修正` 項目数が非常に多いネットワークフォルダーでも、Arkeに戻った際に他所で追加・削除された内容が表示され、その間に接続が切れたとしても、アイテムがリストから消えることはなくなります
- `修正` サーバーやスマートフォンから開いたファイルはコピーであり、変更は書き戻されないことを表示します
- `修正` フルアクセスを拒むスマートフォンも、エクスプローラーのように少なくとも読み取り用に開けます <!-- issues: 2960 -->
- `修正` ファイルの時刻を正確に一覧しないFTPサーバーでもファイルの置き換えができ、名前が使用中として拒否されなくなりました
- `修正` Arkeの実行中にサーバーが消えたマップ済みネットワークドライブは、エクスプローラーのように赤い×印で表示されるようになりました <!-- issues: 3029 -->
- `修正` 「この一覧から削除」で、Windowsが一覧するネットワーク場所を元に戻せる形で削除でき、エクスプローラーで削除した場所はすぐにArkeからも消えます <!-- issues: 3074 -->

### キーボードショートカット

- `修正` ごみ箱に文字を入力すると、フォルダーのように名前がその文字で始まる項目にジャンプします。中国語、日本語、韓国語の入力方式でも同様です
- `修正` Ctrl+D や独自の削除ショートカットがごみ箱で動作するようになり、「削除」と同じ確認表示が出るようになりました <!-- issues: 2997 -->

### 設定・更新・その他

- `修正` スペイン語のテキストはより自然に読め、終始フォーマルな口調で書かれており、ネイティブスピーカーによる修正も含まれている
- `修正` PC上の何かに途中で止められた更新でも、Arkeが使えなくならなくなりました。以前のバージョンが再び起動し、できるだけ早く元の場所へ戻ります <!-- issues: 3043 -->

## 0.15.1.2

### 変更

- 新機能紹介（What's New）タブを日本語化しました。表示言語が日本語のとき、更新内容が日本語で表示されます（`CHANGELOG.ja.md` を追加し、本家 v0.15.1・v0.15.0 のノートを翻訳しました。それより古い版は見出しのみ日本語で、本文は英語のままです）
- 今後の本家追従でも、新しい版のノートを日本語化してから配布します

## 0.15.1.1

### 変更

- 本家 v0.15.1 の修正を取り込みました。ごみ箱への並べ替えボタン追加と、元の場所列を広げすぎても消えなくなる修正、カラム表示で左側の列の項目への右クリックメニューとコピー／削除などのショートカット、ピン留めした Home・ごみ箱タブが再起動後もそのページのまま戻る修正、サイドバー・右クリックメニュー・表示とアイコン・プレビュー・検索・ファイル操作とアーカイブ・ネットワーク場所・キーボード・タッチと読み上げ・設定と更新まわりの多数の修正を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブとページの構成に合わせました。ごみ箱の並べ替えと元の場所列はペイン列の中で働き（元の場所列はペイン列が狭いときは従来どおり隠れます）、カラム表示の選択表示も選択していないペインのグレーアウトと両立します
- 本家のタイトルバーのタブ、サイドバーの縦タブ向けの変更は、フォークのペイン親・ペイン内複数タブの形と競合するため適用していません

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、選択していないペインのグレーアウト、両ペイン横断の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.15.1.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.15.1 (2026-12-26)

### 使い方が変わった点

- `変更` スペースキーのプレビューで上下キーを押すと、アイコン表示でも1行分ではなく前後の項目へ移動するようになりました <!-- issues: 2774 -->

### サイドバーとホーム

- `修正` 折りたたんだサイドバーには、フルパスではなくドライブレターのないネットワーク上の場所がアイコンとして表示されています。 <!-- issues: 2548, 2884 -->
- `修正` 「展開してフォルダーを開く」をオンにすると、サイドバーがネットワークドライブ上の現在のフォルダーまでスクロールします <!-- issues: 2477 -->
- `修正` 言語変更後、Arkeを再起動するまで、サイドバーの「デスクトップ」「ダウンロード」およびその他のフォルダー名が以前の言語のまま固定されていた
- `修正` お気に入りは、メニューの「お気に入りに追加」がオフになっていても、メニューから削除できる <!-- issues: 2785, 2761 -->
- `修正` レイアウト編集で、サイドバーのパーツ名が設定ボタンに被らなくなった <!-- issues: 2881 -->
- `修正` サーバーが不在のネットワークドライブは、切断後に名前が表示されないままサイドバーに残り続けることはなくなった
- `修正` サイドバーのお気に入りに、それぞれ枠線が表示されなくなった

### タブ・ペイン・ウィンドウ

- `修正` 固定したホームまたはごみ箱タブが、再起動後にフォルダーとして戻らなくなる <!-- issues: 2604 -->
- `修正` 上のフォルダーを削除した後、タブが「このフォルダーは空です」の表示のままにならなくなりました <!-- issues: 2605 -->
- `修正` ダウンロード、デスクトップ、またはその他の自分のフォルダーにあるタブに、フォルダーを移動した後でもそのフォルダーのアイコンが表示される <!-- issues: 2622 -->
- `修正` パスバーで、フォルダーの正式名称の後にTabキーを押すと、「上」ボタンにジャンプせず、そのフォルダー内に移動してしまいます。 <!-- issues: 2571 -->
- `修正` ホームや設定のタブをドラッグすると、フォルダーではなくそのページのアイコンが表示されます
- `修正` サイドバーのタブは、折りたたまれたセクションや閉じたレイアウトエディタによってタブを一覧表示するスペースがなくなった場合、スタックされたままではなくなる

### 右クリックメニュー

- `修正` 右クリックメニューにさらに多くのオプション項目が直接表示されるようになったため、オプションがない場合に「その他のオプション」は表示されなくなりました。 <!-- issues: 2538 -->
- `修正` 「送信先」やその他のピン留めされたメニューコマンドが、メニューを開いてすぐに名前を変えなくなった <!-- issues: 367 -->
- `修正` コンテキストメニューをカスタマイズすると、ダークテーマではWindowsの「共有」などの黒いアイコンが表示される
- `修正` 選択した項目の下に区切り線を入れる場所がないとき、「区切り線を追加」がその理由を説明するようになりました <!-- issues: 2590 -->
- `修正` 「その他のWPS Officeツール」などのサブメニューを持つピン留めコマンドは、メニューの残りの部分が読み込まれると、そのサブメニューが保持されます。 <!-- issues: 2594 -->
- `修正` ごみ箱の右クリックメニューに「切り取り」が表示されるようになりました（これまではキーボードでしか選べませんでした）

### 表示・アイコン・外観

- `修正` 詳細およびリストでの名前変更において、上下のボックスからテキスト選択範囲をドラッグしても、名前の先頭や末尾にジャンプしなくなりました。 <!-- issues: 2633 -->
- `修正` 列表示：左側の列の項目にはそれぞれ右クリックメニューがあり、コピーや削除などのショートカットはクリックした項目に対して動作する <!-- issues: 2593 -->
- `修正` サイズごとにグループ化され、フォルダーがファイルの中に振り分けられているため、「フォルダー」の見出しは1回だけ表示される
- `修正` 写真ビューでの名前変更はフルネームが表示されます <!-- issues: 2773 -->
- `修正` 別のプログラムでビューやフォルダーを変更すると、アイテムのチップが消えます
- `修正` フォルダーを閲覧しても、オンライン限定ファイルが別のプログラムのステータスマーク用にダウンロードされなくなった <!-- issues: 2836 -->
- `修正` クラウドフォルダーの同期から除外されたアイテムに、バックアップされたかのような緑色のチェックマークが表示されなくなった <!-- issues: 2834 -->
- `修正` フォルダーアイコンには、JPEG XL、HEIC、AVIF、Camera Raw形式の写真も表示されます <!-- issues: 2868 -->
- `修正` Arkeはフォルダーごとの表示を覚えており、もはや直近の1,000個だけではない <!-- issues: 2879 -->
- `修正` 詳細ビューでSize列のテキストがType列やDate列よりも大きくなっていた問題を修正 <!-- issues: 2752 -->
- `修正` レイアウトエディタでボタンをドラッグしても、その下のファイルがスクロールしなくなった

### プレビュー

- `修正` 小さな画像は、ぼやけるまで拡大されるのではなく、プレビューペインに元のサイズで表示されます。 <!-- issues: 2559 -->
- `修正` スプレッドシートのプレビューを最後までスクロールしても、行番号は行の横に表示されたままになります <!-- issues: 2534 -->
- `修正` スペースキーでプレビューを開くと、入力メソッドも全角モードで表示される <!-- issues: 2790 -->
- `修正` WindowsがHEIC、動画、PDFのサムネイルを生成するプロセスを起動しない場合、Arkeはよりシンプルな方法で再度試行し、その理由をログに記録します。 <!-- issues: 2885 -->
- `修正` WindowsでPDFが描画できない場合、プレビューでは別のPDFプログラムが提供している形式で最初のページが表示されます（提供されている場合）。
- `修正` テキストプレビューのスクロールバー上で、ポインタがテキストカーソルのままになったり、リサイズカーソルに変わったりする問題を修正しました <!-- issues: 2693 -->

### 検索

- `修正` インデックスサービスが追従している間、コンピュータ全体の検索に含まれる外付けドライブがタスクバーから排出できない問題を修正しました。 <!-- issues: 2557 -->
- `修正` 混雑した道や低速走行時、検索インデックスが何度も再構築されなくなり、更新中にArkeがフリーズすることもなくなった

### ファイル操作とアーカイブ

- `修正` スマートフォンやサーバーからコピーしたファイルやフォルダーは更新日時が保持され、SFTPサーバーやそれに対応したFTPサーバーへのアップロードも同様です。 <!-- issues: 1999 -->
- `修正` アーカイブマネージャーからファイルをドラッグアウトしても、展開されるまですべてのArkeウィンドウがフリーズしなくなった <!-- issues: 2596 -->
- `修正` MobaXtermのファイルブラウザからドラッグしたファイルが、ダウンロードされたまま放置されるのではなく、届くようになった <!-- issues: 2499 -->
- `修正` フォルダーやタブに何かをドロップした直後に、その上にツールチップが表示される問題を修正しました
- `修正` Windowsで1画面ずつスクロールするように設定している場合に、マウスホイールがフォルダーの末尾まで飛んでしまう問題を修正しました <!-- issues: 2660 -->
- `修正` ごみ箱をドラッグして広げると、元の場所の列が完全に消えてしまう問題を修正しました <!-- issues: 2669 -->
- `修正` 固定パスワード付きRARファイルでパスワードウィンドウが何度も再表示される問題を修正：Arkeがロック解除できないと表示し、別のプログラムで開くことを提案する <!-- issues: 2639 -->
- `修正` 大きな背景画像やアニメーション画像は、メモリ消費量が大幅に少なくなります
- `修正` 名前を変更中にEscキーを押しても、リスト内で入力メソッドがテキストを構成中の場合は名前がクリアされなくなった
- `修正` 管理者として続行：既にコピー済みのすべての項目について確認することなく、拒否された項目のみをコピーする <!-- issues: 2698 -->
- `修正` 他のプログラムが提供するクラウドやネットワークフォルダーを離れる際に、Arkeが自動的に終了する問題を修正 <!-- issues: 2701 -->
- `修正` リンクケーブルやKVMツールを介して別のPCでコピーしたファイルは、表示されているフォルダーに貼り付けることができます。 <!-- issues: 1705 -->
- `修正` 切断したアイテムの一部しか移動できなかった場合、再度貼り付けると他のアイテムも移動する <!-- issues: 2703 -->
- `修正` F2 は、Ctrl+A で選択したすべての項目を、最初に何もクリックしていなかった場合でも上書きします。 <!-- issues: 2837 -->
- `修正` Arkeで開いた、あるいは展開したアーカイブ（RAR、tar.xz、その他のWindows形式）は、Arkeで使用されていないと判断された時点で、すぐに削除または移動できます。 <!-- issues: 2889 -->
- `修正` パスワードに中国語などの英語以外の文字が含まれているzipは、システム独自のエンコーディングでパスワードを書き込むプログラムによって作成された場合に開く <!-- issues: 2867 -->
- `修正` 実行中のコピーの進捗ボタンは、ホーム、設定、ごみ箱、およびその他のページにも表示されており、そこから一時停止やキャンセルが可能です。 <!-- issues: 2821 -->
- `修正` 棚は一番古いものを落とすのではなく、置いたものをすべて保持し、タブにすべて一覧表示される
- `修正` Windowsで無効にしたり変更したりしていても、新しいショートカットの名前に「- Shortcut」と付いてしまう問題を修正 <!-- issues: 2736 -->
- `修正` Arkeが誤読するRARファイルの展開時に発生する不明瞭なエラーを修正：Arkeが読み取り不能と表示し、別のプログラムで開くことを提案するようになりました <!-- issues: 2347 -->
- `修正` ごみ箱内の名前の横の空白部分からドラッグすると、選択ボックスが描画されずにアイテムが移動してしまう問題を修正 <!-- issues: 1362 -->
- `修正` ごみ箱にはフォルダーの並べ替えボタンがあり、そのアイコン表示では列見出しが表示されなくなった <!-- issues: 1042 -->

### ネットワーク場所

- `修正` FTPサーバー上のフォルダーを開いても、同名のフォルダーだけが表示されなくなったり、「ディレクトリではありません」で失敗したりするようになった <!-- issues: 2467 -->
- `修正` Runボックスなどからプリントサーバーを開くと、エクスプローラーでも開き、プリンターが一覧表示される <!-- issues: 2142 -->
- `修正` スマートフォンやサーバーのフォルダーで「新しいウィンドウで開く」を選択すると、WindowsではなくArkeで開き、アプリの起動を求められる
- `修正` ネットワーク共有やマップ済みドライブのプログラムには、それぞれ独自のアイコンが表示され、そこにあるサムネイルのように一つずつ読み込むことができます。 <!-- issues: 2892 -->
- `修正` FTPサーバー上のロシア語やその他の非英語のファイル名が疑問符で表示され、開かない問題を修正 <!-- issues: 2678 -->
- `修正` スマホのFTPサーバー上のファイルが、サーバーにないと言われて開かない・コピーできない <!-- issues: 2722 -->
- `修正` プリンターのみを共有するサーバーは、アドレスバーに入力すると、ファイルエクスプローラーでも開き、そこにプリンターが一覧表示される <!-- issues: 2758 -->
- `修正` FTPサーバーへのアップロード時にファイルが破損して届いたり、受信中にサーバーが一時停止して「サーバーが応答していません」とエラーが出たりする場合の修正、およびアップロード後の各ファイルサイズの確認 <!-- issues: 2927 -->

### キーボードショートカット

- `修正` Shift+BackspaceはBackspaceのようにテキストボックス内の文字を消してしまうため、それを送る入力方式でベトナム語を入力するとうまくいく <!-- issues: 2565 -->
- `修正` Ctrl+Shift+6（詳細）などのショートカットは、Arkeを開いた状態でキーボードレイアウトを切り替えても引き続き動作します
- `修正` Right Alt+Enter は、ロシア語やポーランド語など、そのキーが AltGr であるキーボードでプロパティを開きます
- `修正` マウスやマクロプログラムによるAlt+左またはAlt+右の操作後に、ビープ音が鳴らなくなった <!-- issues: 2719 -->
- `修正` TabとShift+Tabはショートカットに設定できる <!-- issues: 2768 -->

### タッチと読み上げ

- `修正` スクリーンリーダーは、表示オプションのスイッチ、検索オプションのショートカット、更新設定、およびマウス下での問題報告のテキストを読み上げます。 <!-- issues: 2507, 2190 -->
- `修正` スクリーンリーダーは、棚からいくつのアイテムがコピーまたは移動されたかを読み上げます <!-- issues: 2203 -->
- `修正` ツールチップを読み上げる設定になっているスクリーンリーダーは、マウスがどこかに乗ったときにArke'sを読み上げる <!-- issues: 2694 -->

### 設定・更新・その他

- `修正` Windows Terminalは、アドレスバーにcmdと入力したときと同様に再び開きます。「ファイル名を指定して実行」ボックスにwtと入力しても何も起きないPCでのことです。 <!-- issues: 2464 -->
- `修正` Arkeをアンインストールしたり、アップデートに失敗して終了した際にプログラムファイルが消えていると、「新しいウィンドウで開く」がエクスプローラーでも同様になる
- `修正` Win+E の設定に、エクスプローラーのアイコンへの追従は Windows が許可する PC でのみ効くと書かれるようになりました <!-- issues: 1281 -->
- `修正` エクスプローラー再起動後に通知領域のアルケのアイコンが復活する <!-- issues: 2777 -->

## 0.15.0.1

### 変更

- 本家 v0.15.0 の変更・修正を取り込みました。ファイルやフォルダーへのタグ付けとタグ検索、サイドバー下部のアイコンから切り替えるワークスペース（開いているタブを覚えます）、お気に入りのグループ化・折りたたみ・並べ替え、Shelf への複数選択コピー／移動、右クリックメニューへのカスタムコマンド追加、サイドバー下部行（設定・Shelf・ごみ箱）の集約、スロバキア語・チェコ語の追加など、多数の新機能と修正を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブとページの構成に合わせました。タグは一覧の名前の横やタイル・写真の隅に表示され、ステータス行のタグ表示とも両立します。ワークスペースやお気に入りグループもペインごとのタブ構成のまま使えます
- 本家のタイトルバーのタブ、サイドバーの縦タブ、分割した各側に独立したタブを持つ形、タブの切り離し（ティアオフ）は、フォークのペイン親・ペイン内複数タブの形と競合するため適用していません。分割ボタンへのドロップで並べて開く操作も、ペインバーに分割ボタンを描かないフォークの形に合わせて見送っています

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、選択していないペインのグレーアウト、両ペイン横断の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.15.0.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.15.0 (2026-12-24)

### ハイライト

- **タグ**：ファイルやフォルダーにはタグを付けることができ、検索でも見つかります。 <!-- media: tags --> <!-- step: タグをファイルにドラッグする | 右下の角から1つ取り出して、ファイルやフォルダーの上に落とします。右クリックでも大丈夫です。 --> <!-- step: タグを指してファイルを探す | それ以外は消えて、フォルダーに何個入っているか書いてある。 --> <!-- step: タグで検索 | 「tag:Review」で検索するか、タグをクリックしてください。 -->
- **ワークスペース**：ワークスペースはサイドバー下部のアイコンで、1クリックで移動でき、タブも記憶されます。 <!-- media: workspaces --> <!-- step: 開いているタブをセットとして保存 | サイドバー下部の「+」をクリックして、名前を付けてください。アイコンや色も選べます。 --> <!-- step: アイコンをクリックして切り替え | すべてのタブが一度に変わります。アイコンを右クリックすると、名前を変更したり見た目を変えたりできます。 --> <!-- step: 再起動後も残っている | 何が開いていたか、どのタブを開いていたかが記憶されます。 -->
- **お気に入りと棚**：お気に入りはグループ分けして折り畳み、順番にドラッグできます。 <!-- media: favorites --> <!-- step: お気に入りをグループ化 | 1つをもう1つにドラッグしてグループを作成します。グループ名をクリックすると折りたたまれます。 --> <!-- step: 棚にファイルを収集する | 異なるフォルダーからShelfのアイコンにファイルをドラッグ＆ドロップしてください。ファイルはそのままの場所に保持されます。 --> <!-- step: 一気に全部置く | 移動先のフォルダーを開き、「コピー」または「移動」を選択してください。 -->
- **自分だけのメニュー**：カスタムコマンド：独自のプログラムやスクリプトをメニューに追加できます。 <!-- media: own-menu --> <!-- step: コマンドを追加 | プログラム、バッチファイル、PowerShellスクリプトはすべて動作します。「設定」 › 「コンテキストメニュー」にあります。 --> <!-- step: 注文に入れてください | 項目を好きな位置へドラッグしたり、いくつかをサブメニューにまとめたりできます。 --> <!-- step: 右クリックで使えます | コマンドは、特定のファイル形式に対してのみ表示できます。 -->

### 使い方が変わった点

- `変更` ホームの見出しをクリックするとその部分が折りたたまれ、もう一度クリックするとまた開く <!-- issues: 1251, 2088, 1766 -->
- `変更` アイコン、写真、リスト表示では、PDFのクイックルックの「左」と「右」でファイルが切り替わり、「ページアップ」と「ページダウン」でページが切り替わります。 <!-- issues: 2416 -->
- `変更` 設定、棚、ごみ箱はサイドバー下部の1行にまとまっています
- `変更` コンテキストメニューの「新規フォルダー」が「開く」の下に移動しました <!-- issues: 2350 -->
- `変更` タッチスクリーンで横にスワイプするとファイルが選択され、戻ったり進んだりしなくなる <!-- issues: 2409, 2452 -->
- `変更` サブフォルダーに上のフォルダーの表示や形式が適用されなくなりました。この設定にするには、ソートパネルの「サブフォルダーにも適用する」にチェックを入れてください。 <!-- issues: 2078, 2116, 1913 -->

### 困っていた問題を探す

下の区分を開くか、Ctrl+F でキーワードを検索してください。

<details><summary><b>サイドバーとホーム</b> 新機能12件、修正8件</summary>

- `新機能` プログラムやショートカットはお気に入りにドラッグできます <!-- issues: 1444 -->
- `新機能` ごみ箱のアイコンで中身が入っていることが分かり、折りたたまれたサイドバーでも右クリックできます <!-- issues: 2213, 2018 -->
- `新機能` ドライブは任意の順序で配置でき、非表示にできます <!-- issues: 1262 -->
- `新機能` お気に入りには専用のアイコンを設定できます <!-- issues: 1205 -->
- `新機能` ドライブやサーバーには新しいアイコンがあり、Windowsのドライブ独自のアイコンは維持される <!-- issues: 2421, 1882 -->
- `新機能` ワークスペースはサイドバー下部のアイコンで、1クリックで移動でき、タブも記憶されます。 <!-- issues: 1459, 1064, 1731, 1759 -->
- `新機能` ピン留めされたタブは、それがピン留めされているワークスペースにのみ属します <!-- issues: 1530 -->
- `新機能` ワークスペースには独自のアイコンと色を設定できます
- `新機能` お気に入りはグループ分けして折り畳み、順番にドラッグできます。 <!-- issues: 1272, 1026 -->
- `新機能` 棚からコピーや移動したい項目をいくつか選ぶと、フォルダーを変更している間も開いたままになります <!-- issues: 1422 -->
- `新機能` よりすっきりとしたサイドバー：ホームは他の見出しと同様の見た目で、お気に入りは淡い枠に配置され、1行の区切り線がタブと各エリアを分けています。
- `新機能` サイドバー上の小さなカードに新しいワークスペースが作成され、名前があらかじめ入力されている
- `修正` ディスクドライブには、常に満杯であることを示す赤いバーが表示されず、ディスク名が表示される <!-- issues: 2317 -->
- `修正` サイドバーのタブの隙間もクリックできます <!-- issues: 2414 -->
- `修正` フォルダーツリーやその他のリストは、ファイルリストと同じ順序で名前がついている <!-- issues: 2479 -->
- `修正` フォルダー自体のアイコンもフォルダーツリーなどに表示される <!-- issues: 2481 -->
- `修正` ドライブが接続されていない間、棚の商品は紛失として表示されなくなる
- `修正` 500個以上のサブフォルダーがあるフォルダーで、サイドバーのツリーリストに最初の500個が名前順に表示される
- `修正` ウェルカムページから開始しても、「お気に入り」から「音楽」や「ビデオ」などのデフォルトフォルダーが削除されなくなった
- `修正` ワークスペースで新しく選択したアイコンや色は、カードの外側をクリックしても「元に戻す」で保持されます。 <!-- issues: 2740 -->

</details>

<details><summary><b>タブ・ペイン・ウィンドウ</b> 新機能5件、修正6件</summary>

- `新機能` 選択したフォルダーに、新しいウィンドウや新しいタブを開くことができます <!-- issues: 1841, 781 -->
- `新機能` 分割ウィンドウの各面にはそれぞれタブがある <!-- issues: 1511 -->
- `新機能` その他の分割方法：分割ボタンにフォルダーをドロップ、タブのメニュー、ショートカット <!-- issues: 2405, 2089, 2278, 1960, 2055, 1090 -->
- `新機能` タスクバーのArkeをShift+クリックすると新しいウィンドウが開きます <!-- issues: 1833 -->
- `新機能` ウィンドウは500ピクセルという狭さでも構わない <!-- issues: 480 -->
- `修正` インターフェースの規模が大きいため、ウィンドウが画面の外まではみ出さなくなる <!-- issues: 2497 -->
- `修正` 独自の名前が付いたピン留めタブは、タブをドラッグ中にEscキーを押すと固定されます
- `修正` 「シングルウィンドウ」をオンにすると、新規ウィンドウを求めるフォルダーもタブとして開く <!-- issues: 2300 -->
- `修正` サイドバーの分割タブは、他のタブと同じ高さになります
- `修正` 「+」ボタンは、それと同じ動作をするショートカットを表示します <!-- issues: 2397 -->
- `修正` 再オープンしたタブは戻る・進む履歴を保持する <!-- issues: 2460 -->

</details>

<details><summary><b>右クリックメニュー</b> 新機能6件、修正4件</summary>

- `新機能` カスタムコマンド：独自のプログラムやスクリプトをメニューに追加できます。 <!-- issues: 218, 303, 1353, 1411 -->
- `新機能` 項目は、自分で名前を付けたサブメニューに入れることができます <!-- issues: 218 -->
- `新機能` 「スタートメニューに追加」 <!-- issues: 1050 -->
- `新機能` 他のプログラムの項目は最初の右クリックからあり、メニューの順序ページでそれらをピン留めできます <!-- issues: 2394 -->
- `新機能` 「貼り付けショートカット」
- `新機能` 上部のアイコン列で他のコマンドも操作できます <!-- issues: 2350 -->
- `修正` 右クリックしてもパソコン全体が一瞬止まることはなくなった <!-- issues: 2436 -->
- `修正` 「～で開く」は、再度確認することなく、選択したプログラムでファイルを開きます
- `修正` メニューを開いた状態で押したキーが、後ろのリストで効かなくなる <!-- issues: 2428 -->
- `修正` コマンドをピン留めしても、別のプログラムの同名コマンドは非表示にならなくなる <!-- issues: 2445 -->

</details>

<details><summary><b>表示・アイコン・外観</b> 新機能10件、修正5件</summary>

- `新機能` フォルダーアイコンは中のファイルの種類を示します <!-- issues: 2185 -->
- `新機能` 文字サイズはWindowsに準じ、フォントは太くも細くも可 <!-- issues: 1413, 329, 1408, 1116 -->
- `新機能` ファイルをマウスでホバーすると、ポインタの下に詳細が表示されます <!-- issues: 865 -->
- `新機能` ファイルにはGit、Subversion、クラウドドライブのステータスマークが表示されます <!-- issues: 271, 743 -->
- `新機能` ファイルにはWindowsのアイコンを付けることができます <!-- issues: 500 -->
- `新機能` ファイルやフォルダーにはタグを付けることができ、検索でも見つかります。 <!-- issues: 312, 1199, 1201, 1831, 1847, 1852 -->
- `新機能` ダークスタイルは純黒でも可 <!-- issues: 2402 -->
- `新機能` 新しい「ビットレート」列 <!-- issues: 2171 -->
- `新機能` 新しいウェルカムページ：使い慣れた設定やArkeの外観を選択し、プレビューを確認した後、フォルダーを開く項目を選び、最もよく使う機能を短いクリップでご覧いただけます。
- `新機能` GitやSubversionで変更のないファイルやフォルダーには緑色のチェックマークがつき、それらが配置されているフォルダーから見たサブモジュールやプロジェクトにもマークがつきます <!-- issues: 271 -->
- `修正` 狭いペインのステータス行にアイテム数が表示されます
- `修正` ベクター描画のアイコンは、写真と区別するためにティール色にしている <!-- issues: 2401 -->
- `修正` Sortパネルは短く、グループ化はその中で選択します <!-- issues: 2078 -->
- `修正` 写真ビューではプログラムのアイコンが大きくなります <!-- issues: 2441 -->
- `修正` リスト表示では、アイテムにクラウドやバージョン管理、その他のプログラムのマークがある場合でも、名前が切り捨てられなくなりました。 <!-- issues: 2696 -->

</details>

<details><summary><b>プレビュー</b> 新機能2件、修正3件</summary>

- `新機能` Arkeが対応していないファイル形式にもプレビューがあります（CAD、CorelDRAW、フォント、あらゆる種類のテキストファイル） <!-- issues: 1037, 365 -->
- `新機能` Quick LookでCtrl+Aを押すと、すべてのテキストが選択される <!-- issues: 2450 -->
- `修正` 写真アプリで写真を開くと、前の写真や次の写真に移動できます <!-- issues: 2172 -->
- `修正` 非常に狭いプレビューペインにより、各詳細がラベルの下に表示されます
- `修正` Quick LookでCtrl+AとCtrl+Cを押すと、長いテキストファイルの冒頭だけでなく、ファイル全体がコピーされます。 <!-- issues: 2450 -->

</details>

<details><summary><b>検索</b> 新機能2件</summary>

- `新機能` 検索結果は一覧のまま名前を変更できます <!-- issues: 2295 -->
- `新機能` タブは再起動後も検索内容を記憶します <!-- issues: 1174, 2278 -->

</details>

<details><summary><b>ファイル操作とアーカイブ</b> 新機能7件、修正7件</summary>

- `新機能` スクリプト実行時にファイルがドロップされたら、それらを使って実行する <!-- issues: 1268, 2057 -->
- `新機能` 権限が必要な箇所は、管理者として圧縮・解凍できます
- `新機能` 圧縮してもう一方のペインに展開 <!-- issues: 1501 -->
- `新機能` フォルダーは、そのプロパティウィンドウから共有できます <!-- issues: 2141 -->
- `新機能` 同じ名前のファイルをどう扱うか尋ねる内容を抽出 <!-- issues: 1818 -->
- `新機能` ディスクドライブを開くと、インストールディスクのプログラムが実行される <!-- issues: 2316 -->
- `新機能` アーカイブは常にフォルダーとして開くことができます <!-- issues: 2069 -->
- `修正` 空のディスクを開くのに、もう時間はかからない
- `修正` 圧縮が中断されたファイルが残したファイルは、次のファイルをブロックしなくなる
- `修正` リモコンプログラムから貼り付けられたファイルは、もはや言葉もなく途切れることなく送られることはなく、丸ごと届かなかったファイルは、保持されるのではなく報告される
- `修正` ファイル選択中は「新規フォルダー」がツールバーに残る <!-- issues: 2385 -->
- `修正` リサイクルボックスには、読み取れなかったアイテムの数が書いてある <!-- issues: 2444 -->
- `修正` Enterキーを押すとファイルが一度だけ開き、何度も開かなくなる <!-- issues: 2700 -->
- `修正` Shift+Delete を押すと、ファイル名の変更ボックスや他のテキストボックスで選択したテキストが切り取られ、ファイルの削除を求められることはありません。 <!-- issues: 2742 -->

</details>

<details><summary><b>ネットワーク場所</b> 新機能1件、修正4件</summary>

- `新機能` 接続されていないネットワークドライブもリストされており、開くと接続される <!-- issues: 1972, 2453 -->
- `修正` RSA 鍵しか持たない SFTP サーバーにも接続できるようになりました <!-- issues: 2465 -->
- `修正` Novell/OESや同様のネットワークフォルダーを開いてもブルースクリーンにならなくなった <!-- issues: 2517 -->
- `修正` 一部のドライブの新しいファイルが、リストに正しく表示されている <!-- issues: 2418 -->
- `修正` sftp:// と打つだけで何もないことが分かる <!-- issues: 2443 -->

</details>

<details><summary><b>キーボードショートカット</b> 新機能4件、修正4件</summary>

- `新機能` コマンドには複数のショートカットを設定できます <!-- issues: 2399, 1425 -->
- `新機能` Shift+Insertで貼り付け、Ctrl+Insertでコピー、プロパティにはショートカットを設定できます <!-- issues: 1425 -->
- `新機能` 棚はキーボードからすべて操作できます <!-- issues: 2203 -->
- `新機能` 「Quit Arke」などのコマンドにはショートカットを設定できます <!-- issues: 2491 -->
- `修正` ショートカットをリセットすると、別のコマンドがそのキーを使用している場合にまず確認が行われます <!-- issues: 2415 -->
- `修正` スペースで項目を選択できます <!-- issues: 2327 -->
- `修正` Shift+Deleteの後、Shiftを離さずにYまたはNで回答 <!-- issues: 2469 -->
- `修正` Ctrl+Tは、設定 › ショートカットおよびコマンドパレットにおいて、「+」ボタンと同じ名称になっています。 <!-- issues: 2397 -->

</details>

<details><summary><b>タッチと読み上げ</b> 修正3件</summary>

- `修正` タッチスクリーン上では、ファイルを他のプログラムにドラッグできる <!-- issues: 1621 -->
- `修正` スクリーンリーダーが設定のドロップダウンリストやメニュー順のページを正しく読み上げる
- `修正` スクリーンリーダーは、ファイルの日付をお使いの日付形式で読み上げます <!-- issues: 2413 -->

</details>

<details><summary><b>設定・更新・その他</b> 新機能3件、修正10件</summary>

- `新機能` 連携インターフェースでは、1つのフォルダー（ランチャー用）の名前変更や検索が可能です <!-- issues: 1879, 953 -->
- `新機能` アルケはスロバキア語とチェコ語を話す <!-- issues: 2326 -->
- `新機能` ライセンスには、Arkeの改造版が何をすべきかが記載されている
- `修正` 管理者の承認が必要な更新項目にはその旨が記載されており、その場で実行できます <!-- issues: 2165, 1765 -->
- `修正` 項目をドラッグすると、設定ページがスクロールします
- `修正` 設定ファイル内の破損した値は、その設定のみをリセットします
- `修正` Arkeが読み込めない別プログラムのドライブ上のフォルダーが、エクスプローラーで開いたままになる
- `修正` 別のプログラムがキー入力を送り続けている間も、マウスはカチカチと反応し続ける
- `修正` 「Arkeでフォルダーを開く」は、バックグラウンド実行がオフの状態で直接オンにできます <!-- issues: 2542 -->
- `修正` 設定、Shelf、ワークスペースは、Arkeの起動時に別のプログラムがファイルを保持していても、失われなくなりました。
- `修正` インポート設定では、実行するプログラムがリストアップされ、同意したときだけ使用されます
- `修正` 設定ファイルのリストに1件の誤ったエントリがあっても、リスト全体がリセットされなくなった
- `修正` 「Arkeでフォルダーを開く」がオフになった後、別のプログラムで同じメニュー項目を変更しても、Win+Eでタスクバーのファイルエクスプローラーが再び開く <!-- issues: 2539 -->

</details>

<details><summary><b>Linux</b> 新機能1件</summary>

- `新機能` 共有フォルダー（SMB）を開くことができます <!-- issues: 1791, 2214 -->

</details>

## 0.14.2.1

### 変更

- 本家 v0.14.2 の変更・修正を取り込みました。設定ファイルから最近使ったフォルダー・ネットワーク場所・セッション（ウィンドウ位置とタブ）を `session.json` に分離し、変更時・別アプリへ切り替えたとき・ウィンドウを閉じたとき・終了時・スリープ／シャットダウン時にだけ保存する省書き込み化（#977）を入れました。検索・一覧・サムネイル・GPU／メモリ使用量の削減、画面読み上げ対応（設定画面の行・Welcome ページ・「ステータス行を読み上げ」#2190 / #2206）、ドラッグ中の修飾キー即時反映（#1474）、ウィンドウ位置とサイズの復元（#2419）、カラム表示の不要な横スクロールバー解消（#2210）、サイドバーの折りたたみとタブ先頭時の余白修正（#2275 / #2267）、外部プログラムや Home・「フォルダーへ移動」からの「フォルダーごとに 1 タブ」（#1891 / #2246）、ネットワークドライブの空き容量表示、開いているごみ箱の自動更新（#1881）、設定画面の検索・並べ替えページのキーボード／読み上げ改善など、多数の修正と高速化を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブとページの構成に合わせました。セッション状態の分離後も、ペイン別のピン留めタブ復元（左右それぞれのペインのタブを v2 セッションとして復元）、両ペイン横断の「フォルダーごとに 1 タブ」重複排除、ペインごとの Home 同期とお気に入りアイコン更新を維持しています
- 本家のサイドバー縦タブ向けの変更・テストは、フォークで縦タブを無効化しているため適用していません。タブの切り離し（ティアオフ）も引き続き無効です

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、選択していないペインのグレーアウト、両ペイン横断の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.14.2.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.14.2 (2026-12-22)

### 修正

- The folders the sidebar tree opens to follow the current folder now stay open when you go to another folder, until you close them yourself (#2192)
- A network drive's branch in the sidebar tree stays open after you leave the drive (#2193)
- When a RAR can't be extracted, the error now names the file that is really damaged or says that files are missing, and the log tells why.
- Replace all in the name-conflict dialog now works when copying to a phone or console over MTP that gives files no date (#2281)
- Copying a folder that holds a saved web page (a page and its _files folder) no longer fails with "name taken"
- A program written over with another of the same name now shows its new icon instead of the old one
- Arke gives back more memory while it waits in the tray with no window open, and when Windows runs short of memory
- With only the tray icon left and no copy running, Arke lets go of the graphics card while you are away (locked, screen off or asleep), giving back the memory and threads the graphics driver kept for it, and takes it back as you return (#966)
- Searching a folder's subfolders goes through every item below it, however many, takes far less memory, and gives it back as soon as you leave the search (#1912)
- Problem reports say where Arke's memory goes: the memory Task Manager shows, video memory, the items your tabs list, what searches keep and the thumbnails held
- A very large folder that takes a while to list keeps showing what it has so far with much less work and memory
- On a hard disk, folder sizes are worked out one folder tree at a time and take turns with thumbnails, so the disk no longer seeks back and forth, and hard disks Windows only describes per physical disk are now recognized (#937, #1280)
- A folder's size is worked out again only when something inside it changed, instead of after ten minutes, and then only the changed folders are read again (#937)
- Opening folders and network shares and moving or switching windows no longer write to the disk each time: the tabs, window places, recent folders and the network shares opened lately are kept in a file of their own beside the settings and saved, only when they changed, when you switch to another program, close a window, quit, or the PC sleeps or shuts down; the settings file is written only when a setting changes (#977)
- Switching back to Arke reads Windows' recent files and Quick Access pins again only when they changed, instead of at every switch
- Minimized windows give back their graphics memory when the system runs short of memory
- Graphics memory taken by thumbnails and large pictures is given back more completely once they are no longer shown
- Each open window takes less graphics memory, about 16 MB less for a 2560×1600 window
- On Linux with X11, an open Arke window that is left alone no longer wakes up on every screen refresh, so it uses less CPU and battery
- Arke does less work on every redraw while a screen reader, or another program that reads the screen's controls, is connected
- An open Recycle Bin now follows files deleted or restored by File Explorer and other programs, on every drive, and Refresh on it lists the bin again (#1881)
- Problem reports now say how many handles, GDI and USER objects and threads Arke holds, and the log notes when one of them doubles, so a slow leak can be found
- The log file no longer holds the folders you open: paths in it have their personal names hidden as they are written (#2027)
- Plugging in or removing a drive reads the drives once instead of once for every tab and window
- Arke in the background wakes up less: it no longer checks the Win+E setting every 30 seconds, and the phone helper no longer wakes four times a second
- A screen reader now reads all the text on the Welcome page, such as the line under its title and what Get started will change (#2188)
- In Settings, a screen reader now reads a row's title and the line under it as text, with the pointer anywhere on the row or moving by text, as well as the notes, states and opened cards (import and export); the row's switch is named after the same title. With the pointer on an empty text box, its hint is read (#2190)
- In Customize menu order, the icon row's buttons (Cut, Copy, ...) can be reached with the keyboard and moved with Shift+Alt and the arrows, Add separator puts the line below the row you were on and comes after the menu in Tab order, and the hint names Shift+Alt+Up and Down (#2013)
- In Customize menu order, a screen reader now reads each row's shortcut key the way it does in the real context menus (#1842)
- A double-click on the title bar sent by a macro or mouse tool now maximizes and restores the window, as a real one does (#1754)
- While dragging files, pressing or releasing Shift, Ctrl or Ctrl+Shift now changes the drag card's move, copy or shortcut line at once, without moving the mouse (#1474)
- With two monitors, right-click menus and dropdowns open on the monitor you clicked on, not now and then on the other one (#2180)
- Folders opened from outside Arke (a double click on a shortcut, Win+E, the command line or the integration API) now follow "One tab per folder": the tab already showing the folder comes forward with it on, and a new tab opens with it off (#1891)
- A shortcut to a folder now opens the folder it leads to in a new tab from a middle click, Ctrl+Enter and the menu's "Open in new tab"
- In Settings › Search, a long folder path no longer runs under its button: it is cut short with "…", and shown whole when you point at it (#2449)
- The folder option "Before files" is now called "Follow the sort direction", which says what it does: folders come first going up and last going down, as in File Explorer; "Always first" keeps them on top both ways (#1837)
- Pictures and camera raw files of any size on network shares and mapped drives get thumbnails: a big picture is read only while it is on screen, and one shown before comes back without reading the share (#2147)
- Presentations and other Office documents on network shares and mapped drives show their thumbnails again, whatever their size
- The button that moves the tabs to the side sits a little apart from the Workspaces button beside it, so a click meant for one doesn't land on the other
- A folder named by its desktop.ini keeps that name in the tab, the window title and the path bar after you open it, matching the list (#2125)
- While Arke waits in the background with no window and you are away (screen locked, display off or computer asleep), the helper processes that serve the right-click menu now close, and start again as you return so the first right-click is as quick as before (#2157)
- In Settings › Context menu, "Add to whole-PC search" is now a row of its own in the menu order: dragging it or turning it off no longer moves "Add to favorites" with it (#2240)
- Turning off "Keep running after closing windows" no longer turns off "Open folders in Arke" and Win+E: they are greyed with a note while it is off, keep what you chose, and work again when it is back on (#2233)
- In Settings › Context menu, every row of the custom menu order can now be moved and turned off on its own: "Open as folder", "Open in split pane", Paste, Undo and the rows only a folder's menu in the sidebar or on Home has (move to the list, rename, remove from this list, eject, format, clean up, forget, make secure, remove from recent)
- A favorite whose folder was renamed or deleted elsewhere can be removed from the sidebar's right-click menu, which now shows only what still works for it.
- Deleting the file shown in the Space preview moves the preview on to the next item instead of closing it, and it closes only when the folder is empty.
- "Always keep on this device" and "Free up space" now update the cloud mark of the selected files right away, in every view.
- Renaming Arke's exe or moving it to another folder of the same drive while Arke runs no longer stops folders from opening: "Open folders in Arke" follows it to its new place
- A copy of Arke that wasn't installed hands folders back to File Explorer when it quits and takes them again when it starts, so moving or deleting its exe no longer leaves folders that won't open anywhere
- The installer offers Simplified Chinese, Traditional Chinese and Vietnamese again (#2301)
- Linux: Open with › Choose another app now opens the desktop's app chooser instead of an "Undo isn't available here" error, Properties no longer offers a Change button that cannot work, and a command a system lacks says so in its own words (#2306, #2325)
- A portable Arke now gives folders back to File Explorer when it finds them still registered to an Arke that was moved or deleted, so a copy made portable after "Open folders in Arke" was on no longer leaves every folder unable to open
- The collapsed sidebar now shows the Linux distributions, phones and cloud folders the full sidebar lists, not only the drives (#2270)
- With the tabs first in the sidebar, the collapsed sidebar no longer leaves an empty gap above them (#2275)
- A favorite whose folder is gone always has "Remove from favorites" in its right-click menu, and the favorites in the collapsed sidebar have that menu too
- The column labels in Settings › Browsing › Details view show the order the columns have, and can be dragged, or moved with Alt and the arrow keys, to reorder them (#2229)
- Clicking the taskbar's File Explorer icon with "Win+E and the File Explorer icon open Arke too" on no longer leaves an empty window named MS_WebcheckMonitor behind Arke (#2324)
- When a program running as administrator asks File Explorer to show a folder, File Explorer's window is hidden sooner while the folder opens in Arke
- Renaming onto a name that is taken works as in File Explorer: a file is offered the next free number, a folder is offered to merge with the one there, and renaming several items skips the numbers in use. When a rename is refused, the rename box comes back with the name you typed (#2150)
- A picture whose file could not be read at the moment it was looked at (in use by another program, or a share that did not answer) is read again next time instead of staying without a size or preview
- Folders and files that carry hidden Windows attributes a NAS doesn't keep can be copied to it, instead of failing with "the mounted file system does not support extended attributes" (#2228)
- Moving folders whose files end up on paths longer than 260 characters works to any drive, as copying them does, instead of failing with "path too long"; a file is only removed from the old place once its copy is complete, and undo brings all of it back (#2234)
- When a phone's or another sync folder doesn't let a file go to the Recycle Bin, Arke asks whether to delete it permanently instead of only saying it failed
- A long file name in a tile view now uses both of its lines before the ellipsis, instead of showing only the first few characters and leaving the second line empty (#2296)
- Ctrl+mouse wheel now moves one view per notch, so going from Details passes through List before the icon sizes whatever the system's lines-per-notch setting is (#2292)
- Full-width brackets, colons and other CJK punctuation in file names no longer show as boxes when Arke is set to English
- With "One tab per folder" on, opening a folder from Home or typing its path in the Go to folder box switches to the tab that already shows it instead of opening a duplicate
- Search and filter boxes now include the Korean syllable still being composed, so results follow each key instead of lagging one syllable behind
- A command you pinned to the right-click menu no longer stays there, greyed, after its program is uninstalled; it comes back by itself if the program is installed again (#2298)
- "This PC" search results keep up by themselves: files that are created, deleted, renamed or moved while the results are open appear or disappear without a refresh, and your selection and place in the list stay where they are (#2343)
- A program started from the right-click menu, such as Windows Terminal Preview, opens in front of Arke instead of behind it
- The Columns view keeps the folders above in view when you go into a folder, as many as fit in the window, instead of scrolling them away; they also stay beside an empty folder (#1836)
- The scrollbar along the bottom no longer stays when the columns fit, as it did with the interface scaled to 90% and other sizes (#2210)
- "This PC" no longer goes on saying that its index is being built after it is done, or after you exclude a folder from search
- Olympus and OM System raw files (.ORF), and DNG files made from them, now show their thumbnail and preview (#2321)
- A very large picture that Arke can't decode itself, such as a big PNG, now shows a preview made by Windows instead of an empty pane, with its real pixel size
- On Linux, "This PC" search now finds files in /home and other folders that are their own btrfs subvolume, as on the default layout of CachyOS, Fedora and openSUSE (#2330)
- New "Read status line" command in the command palette (and assignable to a key in Settings › Keyboard shortcuts) that reads the status line out to a screen reader, also with the taskbar set to hide itself, where NVDA+End can't reach the window's status bar (#2206)
- A Photoshop or Illustrator file saved without a thumbnail of its own now shows the thumbnail the program that made it provides, as File Explorer does, in the icons view and the preview pane (#1567)
- An address pasted into Add network location with its password in it (ftp://user:password@host:port/folder) now connects: the password goes into the Password field. (#2151)
- Zooming into an SVG in Quick Look now keeps it sharp: the part on screen is drawn again from the vectors at the size shown (#1358)
- Renaming a saved workspace now finishes with the Save button too: it no longer saves the open tabs as another workspace and loses the new name. (#2051)
- On systems where Arke can't connect to SMB shares yet (Linux), Add network location no longer offers Shared folder, and typing smb:// or \\server\share in the path bar says so and points to Network, where shares mounted by the system show up. (#1791)
- Copying a big file from the top level of a USB drive shows its progress, speed and time left, instead of "Finishing…" with a full bar from the start (#1332)
- Folder sizes count what is in folders whose path is longer than 260 characters
- Moving a folder into one of the same name no longer leaves it behind empty when it has its own icon or is marked read-only
- Turning on content search no longer hides the folders before you have typed what to look for
- Network drives on Home show how full they are, as they do in the sidebar (#1667)
- Picking the column the list is already sorted by in the Sort menu or the right-click menu's "Sort by" now reverses the order, as in File Explorer
- Arke running in the background no longer stops answering folders opened from other apps and Win+E, until restarted, after a program that asked it left at a bad moment
- The icons of programs and shortcuts are now as big as thumbnails in the icons view and the Recycle Bin, and larger in the photos view (#2315)
- With the tabs first in the sidebar, there is one line under them instead of two, as close to them as it is to the places when the tabs are last (#2267)
- Whole-computer search leaves out the folders for temporary files also where the TEMP and TMP variables moved them (#2371)
- With the tabs on top, the "All tabs" and scroll buttons go away as soon as closed tabs leave room for the rest (#2376)
- Arke no longer keeps hidden windows that never answer, which could make another program that asks every window wait forever
- A folder given an icon of its own while Arke runs shows it right away, and F5 reads icons again; before, some kept the plain folder until Arke was started again (#2364)
- Sorting a "This PC" search by date or size now goes through everything that matched: searching for `.mp3` and sorting by date could leave out the newest files when more than 1,000 matched. A search with only filters also puts files on network drives in their place among the others
- On a Windows that is too old for it, such as Windows Server 2016, Arke now says which version it needs instead of closing without a word (#2352)
- Thumbnails with a transparent background that come from another program, such as Aseprite's, no longer show blocks of color behind the picture or shadows in the wrong color (#2370)
- The page for customizing the menu order says that all right-click menus share one order and the same hidden items
- "Show in folder" from some programs, such as download managers, opened the folder without selecting the file, and the program could hang for 20 seconds; the file is selected now (#1336)
- A window closed with its close button or Alt+F4 opens again at the place and size it had; the 0.14.2-rc.1 preview opened it small, at the top left of the screen (#2419, #1754, #1652)
- A screen reader now reads the shortcut keys in the context menu of text boxes (address bar, search, rename, Properties), as in the other context menus (#1842)
- On Windows 10 1809 (LTSC 2019) the window can be resized by its left, right and bottom edges and its corners again, not only by the top (#1868)
- Picking which menu to arrange with the keyboard, on the menu order's page, no longer closes Arke
## 0.14.1.1

### 変更

- 本家 v0.14.1 の変更・修正を取り込みました。プレビューペインの幅を列の幅にかかわらず自由にドラッグでき、ウィンドウに合わせて伸縮して元の幅に戻るようにしました（#1684）。ごみ箱の元の場所列は、一覧の Name 列に十分な幅が残らないときに隠れるようにしました（#1948）。メニューの「新しいタブで開く」は背後でタブを開き（#2092）、フォルダーのショートカットから開いたときは既存のタブを再利用します（#1891）。ピン留めした Home タブが Home のまま留まるようにしました。ディスクの取り出し表示、画面読み上げ、プロパティ、検索インデックスの省電力・省書き込み、FTP / WebDAV、仮想デスクトップなどを含む多数の修正と高速化を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブ構成に合わせました。プレビュー幅の比率保持とドラッグ範囲、ごみ箱の列判定、ピン留めタブのフォルダー保持、サイドバーの「新しいタブで開く」はフォーカス中のペインで動作し、両ペイン横断の「フォルダーごとに 1 タブ」重複排除もそのまま適用されます
- ペインの選択表示を反転しました。選択中のペインは通常の背景のまま、選択していないペイン全体（タブバーと一覧）がグレーアウトして薄く表示されます。薄くなっているペインをクリックするとそちらが選択され、グレーアウトが移ります
- 「フォルダーごとに 1 タブ」の重複排除をペイン単位から両ペイン横断にしました。サイドバー、Home、パスバー、新規タブピッカーなどから開くとき、もう一方のペインに同じフォルダーのタブがあれば新しいタブを作らず、そちらのペイン・タブを有効化します（背景で開く場合はそのタブが点滅します）。設定が OFF のときは従来どおり重複できます。「もう一方のペインで開く」のような明示的な操作は従来どおりそのペインに開きます

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、選択していないペインのグレーアウト、両ペイン横断の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.14.1.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.14.1 (2026-12-20)

### 修正

- Ejecting a disc drive now says the disc was ejected instead of "can be safely removed" (#1997)
- A folder's size on disk now matches Windows' Properties for files compressed by Windows (Compact OS) and for compressed files counted from the drive's file table (#1995)
- With a screen reader running, the right-click menu of a text box (address bar, search box, rename box, Properties name) now reads its first row as focused, and the arrow keys and Enter work from there (#1842)
- In a folder's Properties, Tab now reaches the "where the space goes" bar and each of the biggest folders, and a screen reader reads them (#1843)
- Setting OneDrive files to "Always keep on this device" (or freeing them) now updates their cloud mark in the list without pressing F5
- A folder's size on disk in Properties now counts compressed files as stored even when whole-computer search is on: the first answer appears at once and the size on disk is corrected a moment later when it differs (#1995)
- With the Shelf moved to the top of the sidebar, the Recycle Bin below it no longer leaves a gap in front of its icon, so the rows line up (#2040)
- "Show in Arke" after exporting a backup opens the folder in a new tab and leaves Settings open (#2045)
- Ctrl+wheel and pinch zoom now pass through the List view between Details and the icon sizes, instead of jumping straight to small icons (#2128)
- The path bar no longer flickers or shows the wrong levels when you go up or into a folder with a long path in a small window (#2129)
- The preview pane can be dragged as wide as you like, even in folders with wide columns such as Downloads, and it then shrinks and grows with the window like in File Explorer, coming back to the dragged width (#1684)
- With the tabs at the top of the sidebar, the tab list starts taller and has a line under it that you drag to set its height (#1866)
- Opening several files from different folders at once, such as search results, now hands them to their program together, so a player gets them as one playlist instead of one file after another (#1979)
- "Send to" items such as "Bluetooth device", "Mail recipient" and apps' own shortcuts now do their job instead of doing nothing (#1877)
- The Recycle Bin's Original location column no longer covers the Name column in a narrow window; it steps aside until there is room (#1948)
- With single click on, pointing at one of several selected files no longer narrows the selection to it, so you can drag them all together (#1949)
- Dragging a selection box while holding Ctrl now flips the items inside it, so you can unselect items by dragging over them (#1950)
- File names with line breaks in an archive are now shown on one line in the preview instead of overlapping the next rows (#1955)
- Deleting, moving or copying tens of thousands of files no longer freezes Arke for seconds when it ends (8 s for 20,000 files), and the operation itself ends sooner
- The installer now speaks more of Arke's languages: Japanese, German, Spanish, Portuguese (Brazil), Russian, French, Korean, Thai, Vietnamese, Italian, Polish and Ukrainian, as far as the installer's own translations go
- A WebDAV server behind a reverse proxy no longer lists its own folder as an item inside itself, a server that refuses a request no longer says "an item with the same name exists", and the log no longer shows the user name in a location's address (#1991)
- Copying files whose path is longer than 260 characters no longer fails with "path too long" on drives where Arke does not use its fast copy (#1905)
- On Linux, after a package upgrade, Arke running in the background now offers "Restart" to switch to the new version instead of still showing the old one (#1920)
- Pressing the mouse back or forward side button twice quickly now steps once per press instead of three times for two presses (#1872)
- Files you delete now show up at once in an open Recycle Bin tab, even while it is still loading (#1881)
- Pressing Delete in the full-window preview now always moves on to the next item instead of sometimes closing it
- The progress bar of a permanent delete now keeps moving until the end instead of stopping partway through a big folder
- "Expand to open folder" now also opens the sidebar tree on mapped network drives listed under Network (#1830)
- Opening a folder shortcut from outside Arke again now brings forward the tab already showing where it leads instead of opening a new tab each time (#1891)
- The whole-computer search index no longer saves itself again every few seconds on a busy system drive (about 100 GB written in 40 minutes): changes inside folders it leaves out are ignored, and the rest are folded in at quiet moments (#2009)
- With "Search this PC" on, Arke no longer keeps part of a CPU core busy while nothing is happening (#2006)
- With "Skip build folders" on, files that change in the bin and obj folders of a .NET project no longer get into the whole-computer index (#2007)
- Excluding a folder from whole-computer search, adding it back, or turning on "Skip build folders" no longer rebuilds the whole index: only that folder is taken out or listed again, and searches stop returning items deleted since the last save in place of others
- Whole-computer search leaves out by default what Windows and programs keep changing and nobody searches for: temporary files, caches and browser profiles under AppData and ProgramData, Windows' Prefetch, update, compatibility, component store and container folders, and Arke's own settings, log and cache folders. The folders themselves are still found, and Settings lists them under "System default exclusions", where each can be added back (#2009)
- Settings' "Folders updated most in the last hour" lists the busiest folders of every drive, no longer moves while you look at it (newer counts wait for "Show the latest"), lets you tick several and exclude them at once, keeps the ones you excluded apart, and leaves out what the default exclusions already cover
- Rebuilding the whole-computer index by going through the folders slows down by itself while the disk is busy with something else, instead of keeping it at 100% (#1992)
- A two-finger pinch on a touchpad now zooms a picture in quick preview smoothly and in step with your fingers, instead of about 1% per gesture (#1921)
- A pinned tab that shows Home now stays on Home when you click Desktop, the Recycle Bin or another folder in the sidebar; the place opens in a new tab
- In Settings › Context menu, the extra "Open with" programs are one Tab stop, and the arrow keys go from program to program, as in the keyboard shortcuts list
- Customize menu order works from the keyboard and with screen readers: the menu and Hidden items are one Tab stop each, the arrow keys go from row to row, Alt+Up or Alt+Down moves a row and Space hides it or shows it again; the page is redrawn to match the rest of Settings, and dragging a row no longer shows a stray line beside the icon row (#2013)
- When Windows stops to read a whole phone or other device again, the status bar says so instead of showing an error after a minute, other folders open meanwhile, and quitting Arke no longer leaves the device stuck until it is plugged in again
- Files copied onto a phone or other device keep the date they were last modified, instead of the time of the copy
- Turning "Skip build folders" off no longer rebuilds the whole-computer index when the search service built it: only the build folders are listed again
- The whole-computer index saves the changes it follows by adding only the new ones to its log, instead of writing all of them again every few minutes, so it writes far less to the disk; a save cut short by a power loss keeps everything before it (#2009)
- The whole-computer index no longer keeps growing with the names of files deleted long ago: when it folds the changes in, it drops the names nothing uses any more
- The whole-computer index keeps what changed since it was saved in far less memory and searches it as fast as the rest, and folders whose contents changed are still sized from the index instead of being walked again (#2009)
- When the whole-computer index folds its changes in, it writes the new index as it goes instead of building a second copy in memory first, so memory no longer jumps by the index's size each time
- The whole-computer index keeps a file per drive: adding a drive indexes only that drive, a drive that is unplugged for a while finds its index again when it comes back, and changes on one drive no longer rewrite the others' index. An index saved by an earlier version is used as it is and split the next time it folds its changes in
- FTP servers that need no sign-in and greet the connection with "230 Ready!" now connect instead of failing with a server error (#2071)
- Copying a new file to an FTP server that answers oddly about names that are not there no longer fails with "an item with that name appeared meanwhile" (#2074)
- Renaming or moving a large folder no longer makes whole-computer search read it again or rebuild the index: its files show under the new place right away
- Folders excluded from whole-computer search while the index was still starting are now left out right away instead of only after a restart
- Whole-computer search no longer stays "updating" when a drive takes too long to answer while its changes start being watched
- Folders on a WebDAV server that answers a folder address without its trailing slash with a redirect can be opened, moved and deleted again (#2094)
- A disc image ejected from a virtual drive program no longer leaves its drive letter in the sidebar and on Home (#2111)
- "Open in new tab" in a menu opens the tab in the background, as Ctrl+click does and as in File Explorer; Ctrl+middle click still opens one in front (#2092)
- Searching this computer no longer indexes WebDAV drives (such as a SharePoint library) on its own, so those drives stop disconnecting; you can still add one to the search by hand (#1592)
- Saved searches (`.search-ms`), such as the ones in Phone Link's Saved Searches folder, now open the way File Explorer opens them instead of failing to list in Arke (#1674)
- A mapped network drive that is not connected is listed again whatever program provides it (such as an SSHFS drive), as File Explorer lists it, and opening it reconnects it (#1908)
- The window's top corners are easier to grab when resizing it
- Win+E, folders from other apps and starting Arke again no longer switch to an Arke window on another virtual desktop: they use a window on the desktop you are on, or open a new one there (#664)
- When Win+E opens File Explorer because a program running as administrator, such as a game, is in front, the problem report now says so
- Files pasted from another computer through a keyboard-and-mouse sharing tool now tell the tool they were pasted, as File Explorer does, and Cancel stops a paste that is still waiting for the tool (#1705)
- The input method's candidate window shows next to the text being typed in every text box, the rename box in the file list included, instead of in the wrong place or not at all (#2140)
- Typing Chinese with an input method in the search box no longer turns into plain letters: the input method stays on in a text box while it has the keyboard (D#2075)
- Files copied in Arke no longer keep other programs waiting on the clipboard after Arke's windows are closed, which could stop copying files out of a Remote Desktop session (#1888)
- Desktop, Downloads and the other user folders you moved to another drive keep their names and icons in the list, the path bar and tab titles (#1820)
- An update that fails partway, for example when a security program takes away the new version, no longer leaves Arke's program file missing, which made File Explorer answer every folder with "Class not registered" (#2169)
- Closing a window lets go of its graphics, touchpad gestures and screen reader support while the window still exists, in the order Windows expects, which is likely what sometimes left Arke unresponsive after its last window closed; if it still happens, the log says at which step (#1409)

## 0.14.0.1

### 変更

- 本家 v0.14.0 の追加・修正を取り込みました。アーカイブをフォルダーのように開く操作（zip / 7z / RAR / tar など）と zip のその場での編集・展開、スマートフォンや電子書籍リーダーへのコピー・移動・名前変更・削除、FTP サーバーのネットワーク場所への追加、右クリックメニューの並べ替えと非表示、Home の無効化とセクションごとの非表示、検索の部分一致ハイライト、動画・音声の長さ列、並べ替えパネルの 1 列化、一覧の列幅追従、既定のアイコンサイズのスライダー、ごみ箱のアイコン表示・サムネイル・表示記憶、パス階層を表示する列表示、JPEG XL のプレビュー、ベトナム語・イタリア語・ポーランド語・ウクライナ語を含む修正と高速化を取り入れています
- 本家の変更は固定 2 ペイン・ペインごとのタブ構成に合わせました。ページは所有するペイン列の中に表示され、もう一方のペインは変わらず操作できます。タブのダブルクリックで閉じる設定と Home 無効化時の新規タブ／ウィンドウの遷移先もペイン単位で働きます。右クリックメニューの並べ替え、設定画面、ごみ箱の表示はフォークの設定と共存します

### フォークで維持している点

- 固定 2 ペイン、ペインごとのタブバー・タブ操作（`Ctrl+Tab`、`Ctrl+1`〜`9`、ペイン間のタブドラッグ）、ペインごとのページ表示
- ペインの向き（左右／上下）、表示密度（既定はコンパクト）、タブの縮小と複数行折り返し、サイドバー上部の検索、折りたたみレールの検索ボタン、ペインバーの表示切替
- タブバー上のホイールによるペイン単位のタブ切替、一覧の空白部分の中クリックによるペイン単位の再読み込み、ペイン単位の「フォルダーごとに 1 タブ」重複排除
- 自動更新後の初回起動で What's New を表示し、更新履歴を TobuHituzi/Arke の Releases へリンク
- TobuHituzi/Arke の Releases からの自動更新（フォークの minisign 公開鍵のみを信頼、4 要素バージョン `0.14.0.1` の比較、フォーク用 `release.yml` と `v*.*.*.*` タグ）

## 0.14.0 (2026-12-18)

### ハイライト

- **Archives open like folders**: Go into a zip, 7z or RAR with a double click, take out just what you need, and change a zip in place: paste, rename and delete inside it. (#515) <!-- media: archives -->
- **Copy onto your phone**: Paste or drop files onto a phone or an e-book reader, and rename, move or delete what is on it. (#737) <!-- media: phones -->
- **FTP servers**: Add an FTP server as a network location and use it like any folder. (#1169) <!-- media: ftp -->
- **Your menu, your order**: Drag the rows of the right-click menu into the order you want, and hide what you never use. (#1431) <!-- media: menu-order -->

### 新機能

- Archives (zip, 7z, rar, tar and the like) open as folders: a double click goes in unless another program is the default for the type, and "Open as a folder" in the menu always does (#515)
- `arke.exe pack.zip` and a type that opens with Arke go into the archive, and with "Open folders in Arke" on, so does an archive another program opens as a folder (#1063)
- Inside a zip, the Details view also shows each file's compressed size and ratio, and in any archive a lock marks what needs the password (#515)
- Inside an archive, Properties shows its compressed size, method and checksum, and "Extract" in the toolbar and the menu extracts all of it beside the archive (#515)
- Files come out of an open archive like out of any folder: open them, copy or drag them to a folder or another program, compress them, and preview them, with the password asked for when one is needed (#515)
- A zip can be changed like a folder: paste into it, drop files in it or straight on its icon, move items out, rename, delete and make new folders, with Ctrl+Z to undo. The old zip is only replaced once the new one is complete (#515) (#1490)
- Searching in this folder lists the names that contain what you typed, as subfolders and the whole computer do; names that only have the letters in order are under "Similar results" (#1096 #1364 #1382)
- While you search, the part of each name that matches is marked, in every view and wherever you search (#1133 #1331)
- Details view has a Length column for videos and audio files, off by default; turn it on from the column header's menu, and click it to sort by how long the files play (#1497)
- The Dimensions column now shows a video's width and height too, and sorting by it puts videos and pictures in one order by their pixels
- Add an FTP server as a network location: browse it, copy files in and out, make folders, rename and delete, with names in UTF-8 or GBK; Arke asks before sending the password and files unencrypted (#1169)
- Home can be turned off in Settings, and each part of it (favorites, drives, network locations and recent files) can be hidden on its own. While Home is off or hidden in the sidebar, new windows and tabs that would show it open your user folder (#1551)
- The right-click menu opens with other programs' items already in it and no longer jumps when they come in
- A folder inside a grouped folder is no longer grouped because of it: grouping now belongs to the folder it was set in, while the view and sort still carry down (#478)
- Settings can now pick how folders are grouped by default, with the same choices as the Group by menu, including keeping folders in a group of their own, for every folder that has no grouping of its own (#1748, #1749)
- The Sort button's panel is now a single column: the columns, Ascending and Descending side by side, then "Group by" and "Folders", which show their current choice and open the other choices beside the panel
- Files extracted from an archive that was downloaded keep the mark of a download, as in File Explorer, so Windows still asks before a program from it runs
- Files and folders can be copied and moved onto phones, e-book readers and other devices connected by USB, by pasting or dropping them, as in File Explorer (#737, #913)
- On a phone or other device, files and folders can be deleted (for good, after asking), renamed and moved between its folders, and new folders made, as far as the device allows (#737, #607)
- A device that can't be written to, such as an iPhone, a camera or a locked memory card, no longer takes a drop only to fail afterwards: the menus don't offer what it can't do, and a drop on it says so at once (#737)
- A copy to a device without enough free space is refused before it starts, a moved file leaves its place only once its copy is complete, and a file cut off partway (cancelled, cable pulled, screen locked) is removed from the device, or named when it can't be (#737)
- A double click on a tab can close it: turn it on under Settings › Tabs and windows › Tabs. Pinned tabs never close this way (#471)
- In the List view each column is now as wide as its own longest name, up to the width of the list, so long names show whole and columns of short names stay narrow (#1736)
- Settings › Browsing › Default view has a slider for the size icons open at, and with Photos for the size of the pictures, in folders that have no size of their own (#1287, #1737)
- The Recycle Bin can show icons at any size, with thumbnails of what was deleted, and remembers the view you chose (#1042)
- A shared folder can be added as a network location without a drive letter: choose None for the letter, and it is listed under Network by its name and stays after a restart (#1291)
- JPEG XL pictures can be previewed in the preview pane and in Quick Look, and get thumbnails, when Windows has a codec for them installed (#1657)
- In the icons view a shortcut to a picture or video shows the thumbnail of what it points to, with the shortcut arrow, as File Explorer does (#1660)
- Network shares and mapped drives now show thumbnails by default; one who had turned it off before has it on once and can turn it off again in Settings › Browsing (#1606, #1698, #1177)
- Home lists phones and other portable devices with the drives, as This PC does, and they come and go as you plug them in (#1713)
- Settings › Context menu › Customize menu order shows each kind of right-click menu as it opens and lets you drag its rows into the order you want: Cut, Copy, Rename and Delete can be rows of their own, pinned commands of other programs can go among Arke's own, separators can be added and removed, and what you don't use, other programs' items included when they are in the main menu, can be dragged into Hidden items (#1431) (#823)
- The columns view now has a column for every level of the path, from the drives down to the current folder: scroll sideways to see the levels above, and click, drag or drop in any of them (#247)
- Arke also speaks Vietnamese, Italian, Polish and Ukrainian (#1041 #1145 #1266 #1330 #1346)
- Go into a zip, 7z or RAR with a double click, take out just what you need, and change a zip in place: paste, rename and delete inside it. (#515)
- Paste or drop files onto a phone or an e-book reader, and rename, move or delete what is on it. (#737)
- Add an FTP server as a network location and use it like any folder. (#1169)
- Drag the rows of the right-click menu into the order you want, and hide what you never use. (#1431)

### 修正

- Searching for text that starts with digits, like `1080p`, also finds names with a capital letter after them, like `1080P` (#1364)
- A video filmed upright now shows the size you see (1080 × 1920) in the preview, not the sideways size it is stored in
- Windows' own minimize, maximize and close buttons no longer show through Arke's when a tool extends the window frame into the window (#788, #1365)
- With "Expand to open folder" on, the tree under This PC now opens to the current folder when it is a favorite too, and the favorite stays the marked row (#1486)
- Folders with tens of thousands of items open faster
- A folder opened from another program, or by starting Arke with it, shows its files sooner, most of all a large one
- The first right-click menus after an update, a restart or quitting Arke no longer take longer to show other programs' items: what Arke learned about them is kept (#726)
- On Windows 10, extracting or listing a compressed tar or a RAR could leave files out without saying so when the PC was busy
- Windows of the last session that come back behind another one are filled by their contents, with no empty strip on the right and at the bottom (#1756)
- An archive opened as a folder has the same icon in its tab, the favorites, Home and the path bar as in the file list
- After an update or a restart, the last session's windows come back in their order on the taskbar and stacked as they were, the one used last in front (#1730)
- Home opened from a pinned tab gets a tab of its own, as a folder does, and the pinned tab keeps showing its folder (#1558)
- Home opened in one side of a split tab takes only that side, and the folder in the other side stays in sight (#1031)
- Closing a split made by dragging one tab onto another gives both tabs back, each with its pin and name; a split made with the button still keeps only the side in use (#1300)
- Tabs show a folder's custom icon, as the favorites in the sidebar do (#1176)
- A folder pinned to Quick Access from "More options" shows in the sidebar at once, without activating the window again (#1735)
- A drive Windows can't read, such as a damaged or unformatted stick, is listed with the other drives, and opening it says why, with Try again and Format (#1516)
- JPEG XL pictures now show their width and height in the Dimensions column and in the preview's details (#1661)
- Thumbnails on network locations are read one file at a time from each server, only for what is on screen, not while a copy to or from that server runs, and not for pictures above 16 MB; a server that stops answering no longer stalls the thumbnails of your own disks (#1606)
- An update no longer brings back a desktop or Start menu shortcut you deleted or moved (#1712)
- The path bar's history list now shows the last folders of a long path and leaves out the middle, so locations that start alike can be told apart; the whole path is in the tooltip (#1724)
- In the rename box under an icon, which wraps long names onto several lines, Shift+Up and Shift+Down select text row by row, and Home and End go to the start and end of the row (#1593)
- Files dragged in from an FTP or SFTP program's remote list are downloaded into the folder you drop them on, instead of the program saying it can't tell where they were dropped (#699, #1373, #1615)
- When the side tabs scroll, the empty space under them no longer takes room from the last tab (#1631)
- The problem report hides the names in a second path on the same log line, too (#1646)
- The problem report also shows which program opens folders and drives through the Directory and Drive commands, and whether it is still there (#1646)
- Fixed a phone that could stay missing from This PC after you unplugged it and plugged it in again (#1713)
- An archive is now opened as what its contents say it is, so a compressed tar named `.tar` or a zip with the wrong extension no longer fails as damaged
- When two copies run at once and the later one finishes first, its progress card no longer stays in the corner with "done" and Cancel; the card goes back to the copy that is still running
- A mail attachment or other file dragged out of a web page in the browser is saved as that file instead of a link to it, shown as a copy you can cancel while the browser downloads it
- A pinned command of another program that turns out not to apply to this item stays in its place in the right-click menu, greyed, instead of vanishing and moving the rows below it (#1431)
- Compressing files that have the same name with different extensions, such as `trip.docx` and `trip.pdf`, names the zip after them instead of after their folder
- Copying a file of 256 MB or more to a drive redirected over Remote Desktop works instead of failing with "The parameter is incorrect" (#1804)
- Opening \\tsclient in a Remote Desktop session lists the drives redirected from your own computer instead of failing with "The network address is invalid" (#1804)
- A drive unmounted by another program, such as cloud storage mounted as a disk or an ejected disc image, leaves Home, the sidebar and its open tabs instead of staying until Arke restarts (#1782)
- Holding the Space bar no longer opens and closes Quick Look over and over: only the press itself does (#1801)
- In a split view, Ctrl+wheel and pinching over the part of Quick Look that lies over the other side now zoom the preview, not the other side's file list behind it (#1802)
- Tooltips and hints that name a key (Back, Forward, Up, Refresh, search, the path box, the view buttons, the status bar's hidden items hint and more) show the key you gave the command, and leave it out when you cleared it (#1778)
- On a Windows without its PDF component, the PDF preview says so instead of claiming the file may be protected or damaged, and PDF thumbnails stop asking for it (#1729)
- While a dialog is open over a pane (names already in use, a confirmation), the pane's keys such as Ctrl+L, F5 or Ctrl+V no longer reach the pane behind it
- When some of the items you delete don't fit the Recycle Bin, Arke now asks before anything moves, so Cancel leaves all of them where they are (#1132)
- While a file operation waits for your answer, its progress bar is empty instead of partly filled (#1132)
- "Get access permanently…" is also offered in the Windows folder, for example in `C:\Windows\Prefetch`, as File Explorer does (#1718)
- Files dropped on a shortcut to a folder now move or copy into that folder, as in File Explorer, instead of only opening it (#1786)
- The drive letter in "Add network location" is chosen in a dropdown instead of two rows of buttons
- The shortcut arrow looks the same on every item: on a picture's thumbnail and on symbolic links it is now Windows' blue arrow too, as on the shortcuts beside them
- A tab on a drive or a network share shows the drive's icon instead of a folder, and so do the path bar's recent locations and the Back and Forward menus
- Selected items stand out more in the dark theme (#1308)
- The preview pane shows a shortcut's own icon beside its name, not a globe
- A file in an archive that two things ask for at the same moment is taken out once, not twice
- On Windows 10, choosing an app to open a file offers "Always use this app" (#1004), and "Change…" in Properties lists the apps instead of pointing to Settings (#1019)
- With "Open folders in Arke" on, File Explorer's "Open in new window" opens a new Arke window at once, without a File Explorer window first (#1528)
- In a narrow window, the names and descriptions in Settings stay readable instead of breaking at every letter; the list or button beside them gets shorter (#1825)
- Grouped by name, folders now go into the groups of their letters with the files; turn on "Folders as their own group" to keep them apart. That choice is greyed out where it makes no difference (#1814)
- Arke no longer crashes when a program that reads the screen asks about a window that has just closed, for example after extracting files (#1810)
- A folder opened from the Start menu comes to the front; Start no longer stays open over Arke (#1824)
- A symbolic link to a file shows the icon or thumbnail of what it leads to, with the shortcut arrow, instead of a blank page (#1854)
- On Windows 11, "Change…" in Properties lists the apps again instead of only pointing to Settings (#1865)
- A button's tooltip and highlight no longer stay behind when the pointer jumps straight out of the window
- A phone goes by its own name in the tab and the path bar, and one that doesn't answer says what to do
- When a folder opened from Home can't be opened, Home stays instead of giving way to another folder
- A copy between a phone's folders shows up at once, and a move a phone refuses says so instead of seeming done
- Files copied from a phone or a server paste again, instead of failing with "No such interface supported"
- Deleting a folder or file made with Arke on a phone no longer leaves the phone unresponsive for minutes
- A phone folder with hundreds of items opens many times faster
- Pasting thousands of files cut in Arke no longer fails with "the clipboard is in use by another program", and other programs no longer wait for the clipboard after such a copy or cut
- Switching a folder to Photos or Icons uses the default size in Settings › Browsing, unless the folder was given a size of its own (#1737)
- In a split tab, Home in the sidebar opens in the side you're in even when the other side already shows Home (#1031)
- Deleting or moving a big folder is faster: its size is no longer worked out again and again while it empties
- An FTP address typed in the path bar with its password, like `ftp://user:password@host`, signs in with it, as File Explorer does; the password is used for this session only and never shows in the path, tabs or history (#1169)

## 0.13.2.3

### 追加

- ファイル一覧の空白部分をマウス中クリックすると、そのペインのフォルダーを再読み込みするようにしました（項目上の中クリックは従来どおり）

### 修正

- 自動更新（手動で差し替えた場合も含む）の後の初回起動で、更新内容（What's New）を開いて表示するようにしました
- What's New の更新履歴リンクを、本家ではなく TobuHituzi/Arke の Releases へ向けるようにしました

## 0.13.2.2 (2026-12-17)

### 修正

- 「フォルダーごとに1タブ」が有効なとき、サイドバーのお気に入りやパスバー入力など、フォルダーを開くすべての経路で同じペインの既存タブを再利用し、重複タブを作らないようにしました

## 0.13.2.1 (2026-12-17)

### 変更

- 本家 v0.13.2 の修正・改善を取り込みました
- ペインのタブバー上でマウスホイールを回すと、そのペインのアクティブタブを切り替えられるようにしました
- TobuHituzi/Arke の GitHub Releases から自動更新できるようにしました


## 0.13.2 (2026-12-15)

### 修正

- Swiping left or right with two fingers on a precision touchpad goes back and forward again (#1635)
- Dragging big files from Arke into File Explorer no longer freezes both until the copy is done (#1583)
- Thumbnails in the photo view no longer disappear and stay blank after scrolling (#1638)
- Searching for text like `.png` finds names with a full-width mark or an emoji in them as exact matches again, not as similar results (#1648)
- A full shelf no longer freezes Arke for half a second each time it checks which items still exist (#1648)
- After you delete several items, the one right after them is selected, not one further down the list (#1587)
- A folder that files are still being copied or moved into can't be renamed until that is done; Arke now says so, where renaming it used to leave two folders with part of the files each
- A big file dragged out of an archive program arrives whole on another drive: Arke waits until the program has finished extracting it instead of moving what is there so far (#1656)
- A new window opens maximized when the window you are using is maximized (#1652)
- A new window opens on the same monitor as the window you are using, slightly down and to the right of it, instead of in the middle of the main monitor (#1185)
- An ISO file opens again after you eject its drive in Arke; before, Windows said it couldn't be mounted until you restarted the PC (#1622)
- Opening a window right when Arke is updating itself in the background no longer makes you wait a few seconds
- Arke no longer closes when a window tool rolls its window up to the title bar while the preview pane shows a file (#1625)
- The folders in the sidebar tree now follow "Show hidden items" and the hidden dot names, as the file list does, and change when the setting does (#1570)
- A pinned folder with no subfolders no longer starts with an expand arrow that only goes away once you click it (#1585)
- A folder name in the sidebar that is cut off now shows its full name when you point at it (#1672)
- A pinned tab on the tab strip now shows its whole name while there is room, with the pin right next to it, instead of cutting names at a fixed width (#1513)
- Opening a folder from Home, such as the C: drive, no longer selects the user folder inside it (#1506)
- Clicking Undo or Close on the notice at the lower right no longer also clicks the scroll bar or the list under it
- With "double-click empty space to go up" on, clicking Retry twice quickly on the error page no longer goes up a folder (#1675)
- `go.mod` and `go.sum` are shown and previewed as text files, no longer as videos, and a `.mod` file is a video or text by what it holds (#1607)
- A very long line in the text preview of a UTF-16 file is no longer cut in the middle of an emoji, which showed a replacement character (#1573)
- In a one-line text box, such as the rename box, Shift+Up selects to the start of the text and Shift+Down to its end (#1593)
- Signing in to an SFTP server with the password left empty tries your SSH agent's keys, and says clearly when there was no key or the server took none (#1628)
- Arke now tells you when Windows doesn't save the sign-in for a network share though "Remember my credentials" was ticked, and one typed as .\name can be remembered (#1650)
- A web address typed or pasted in the path bar opens in your default browser, instead of an error about an item with that name. Addresses on a WebDAV server you saved still open in Arke; type a new one with davs:// (#1627)
- Names starting with a dot are dimmed like other hidden items when Arke treats them as hidden and hidden items are shown
- The icon views show each item's cloud state in its corner, as the Details view does after the name
- The photo wall marks items as the other views do: their cloud state, hidden items dimmed, a link's arrow, the icons of Desktop, Downloads and the like, and the small icon of the app that opens a file
- Search results look like the items in their folders: names follow "Show file name extensions", hidden and cut items are dimmed, and cloud states and folders' and programs' own icons show
- Search results show the sizes of folders that Arke has already worked out
- Search results have check boxes too when they are turned on for the file list
- The recent files on Home follow "Show file name extensions"
- A folder's contents in the preview follow the same settings for hidden items, dot names and protected system files as the file list, and change when they do
- The menus in the sidebar, on Home and in the address bar follow Settings › Context menu too: rows turned off there stay off until Shift is held, and the order set there is kept
- Commands pinned from "More options" show on the first level of the menus in the sidebar, on Home and in the address bar, and the pin works in their "More options" too (#1535)
- The menu of a recent file on Home, and of a file among the favorites, has "More options" with the commands of other programs
- The menu of a recent file on Home has Copy and "Add to favorites", as in the file list
- The menu of a folder in the sidebar's tree has Cut, Rename and Delete, and folders, drives, favorites and network places in the sidebar and on Home have Paste, all working as in the file list
- After a folder is renamed in Arke, or the rename is undone, its favorite opens it under the new name; so do tabs showing it on a server or on Linux
- Pasting a picture or text from a folder's menu makes the file in that folder, instead of an empty one beside it
- Renaming in the Properties window asks before changing a file name extension, and offers to continue as administrator where that is needed, as in the list
- Removing a favorite from the file list's menu offers Undo, as in the sidebar, and a favorite file put back by Undo opens as a file again
- When a file, a terminal, File Explorer, Format or Disk Cleanup can't be opened from the sidebar or Home, Arke says why, as the file list does
- Ctrl+Enter with several folders selected opens each of them in a new tab, up to eight at once, instead of only one
- Pasting a folder into itself, or into a folder inside it, is refused before anything is moved or copied, and Arke says why
- Ctrl+Z after extracting into a new folder moves that folder to the Recycle Bin while nothing in it has changed; where an extraction can't be undone, Arke says so instead of undoing the operation before it
- The operation center offers Undo for compressing and for extracting into a new folder
- Ctrl+Z also undoes making shortcuts and restoring items from the Recycle Bin, and undoing "Move to new folder" takes the empty folder away too
- After opening a saved workspace, one Ctrl+Shift+T brings back all the tabs it replaced, however many there were
- Deleting many files at once on drives such as Google Drive no longer stops on "An unknown error has occurred" when together they don't fit the Recycle Bin, where Try Again deleted all of them permanently: what fits goes to the Recycle Bin, and Arke asks about the rest (#1132)
- Ctrl+Z and Ctrl+Y also undo and redo file operations on Home, on the Recycle Bin page and in the sidebar
- The context menu no longer closes by itself when a program's menu extension takes the focus for a moment (#1707)
- Cloud folders that hold online-only files show the cloud mark, as in File Explorer, instead of the check of a folder that is all on this PC
- Ejecting a disc used like a USB drive lets Windows finish writing it first, as File Explorer does, instead of opening the tray at once (#1678)
- One cloud sync program that Windows can't read no longer hides the other sync folders from This PC and the sidebar
- Folder sizes of local folders are counted with the fast walk again
- Pictures in a folder on an SFTP or WebDAV server show their type icon and name in the photo view instead of staying blank
- Alt+Enter no longer opens a Properties window for items on an SFTP or WebDAV server, which walked folders and downloaded pictures there; the menu never offered it
- Ctrl+N in a folder on an SFTP or WebDAV server opens a new window the way the menu does for a server folder, without trying to open that folder in it
- With two panes on the same folder of an SFTP or WebDAV server, a change made in one pane now shows in the other too
- Folders on an SFTP or WebDAV server no longer offer sorting or grouping by created date or picture size, which a server can't give
- A share or a mapped drive is now recognised as on the network however its path is written (with forward slashes, or as a \\?\ path), so listings, searches and copies treat it the same everywhere
- On Linux, Arke's icon shows in the dock right after installing it with `install.sh` (#1704)
- On Linux, a symbolic link to a folder is shown, sorted and opened as a folder (#1703)
- Typing in the file list when no name matches plays Windows' default sound, as in File Explorer (#1693)
- Screen readers read a file as its view shows it: only the name in the icon and list views, and the columns shown, in their order, in Details (#1687)
- The layout editor always has the keyboard on one of its items, over Home and with the sidebar collapsed too; the arrow keys move between them, and a screen reader says which keys move and hide an item (#1690)
- A problem report opened on GitHub now fills the form with the warnings, errors and crashes from the log and what happened around the latest error, not just the newest start-up lines
- The problem report page and the GitHub form now say that the complete report is on the clipboard, to press Ctrl+V in the Log box to use it, and to drag the saved file in when it is too long
- When a file operation fails, the log now keeps one line with the kind of place, the error code and what ran it, without any file or folder names, so a problem report tells what went wrong
- A problem report now also says the full Windows version, which libraries from other companies Arke has loaded, the module of the latest crash, context menu extensions that held a menu up, and how the monitors and Arke's window are scaled, all shown before you send it
- The shortcut for searching this PC from any program can now be recorded with Alt and Shift plus a punctuation key, such as Alt+Shift+. (#1688)
- A name that starts with a dash and is cut short in a narrow column keeps its dash, instead of showing only the ellipsis (#1345)
- After you change the system or user environment variables, programs and terminals started from Arke get the new values without restarting Arke, as from File Explorer (#1568)
- A folder's size in the Size column updates after files inside it are moved away or deleted from another tab or window, without going away and back or pressing F5 (#1349)
- Context menu commands of installed apps that hold a submenu show it, as in File Explorer, instead of a single row, and submenus within them show too (#1691)
- With several folders selected, the menu has "Open in new tab" and "Open in new window" too, which open each folder in its own, up to 8 at once
- An update that can't be installed no longer leaves the PC without Arke, where no folder opened: the version from before comes back and starts again, and if even that can't be done, File Explorer opens folders. The installer's log is kept in `%LOCALAPPDATA%\Arke\setup-failed.log` (#1723)
- An update goes in while a window opened from "More options" is still there, or while Arke's menu helper hangs, without ending it: the window stays open and goes on with its work. Before, the update waited up to half a minute with no Arke running and then closed that window, and you could have to end Arke's processes yourself (#1739)

## 0.13.1 (2026-12-15)

### 修正

- Files copied from a server or NAS are on the clipboard at once, and a paste right after copying waits for them instead of pasting what was copied before
- With the preview pane open, Up and Down in Quick Look over icons move by the rows you see, not by the wider layout without the pane (#1483)
- The search panel now tells screen readers the shortcut of each search scope, not only shows it (#1033)
- The ARM64 installer says which installer to download instead when it is started on an x64 PC, rather than that Windows isn't supported (#1507)
- Quick Look and the preview pane show HEIC, HEIF and AVIF pictures large, not at the size of the list's small thumbnail (#1392)
- In Settings, the keyboard shortcuts list is now a single Tab stop: the arrow keys, Home, End, Page Up and Page Down move between commands, Enter or Space records a new key, and Delete removes the command's keys (#881)
- The spreadsheet preview shows merged cells as one cell across their columns and rows (#1402)
- The Photos view leaves no empty places at its end after pictures are deleted or added (#1148)
- The Recycle Bin and the Shelf, as sections of their own in the sidebar, now have their icons lined up with Home, This PC and Network instead of indented (#1028)
- Screen readers read out how far a long copy, move or other file operation is and the time left as it goes on, and say when it is done
- With tabs on the left, the folder icon of a split tab now lines up with that of a tab with one folder (#1504)
- When names are already taken, pressing Replace all, Keep both or Skip all moves the keyboard to Continue, so Enter starts the copy instead of choosing again
- With a context menu open, Delete and Shift+Delete no longer delete the selected files, as in File Explorer; the menu's own Delete (D or its button) still does (#845)
- Splitting a pinned tab gives a side that can go to any folder, also one open in another tab; the side the tab had keeps the pinned folder (#1366)
- The Photos view lays pictures out from left to right, so their order is easier to follow, and looks the same after you sort another way and back (#1545)
- When a copy, move or other file operation took more than 10 seconds and you are in another program, a Windows notification says it is done or why it failed; click it to go back to Arke
- Tabs stacked in a short window always show the current one as a card; it could lose its background as you switched tabs or Arke started, with the cards behind it drawn over its name (#1588)
- Starting Arke on a drive from a PowerShell script (`Start-Process arke '"D:\"'`) opens the drive instead of an error page
- A command of another program pinned to the context menu gets only the selected items, as in File Explorer, also when clicked before the whole Windows menu is read: comparing two folders with WinMerge no longer adds the folder they are in (#1368)
- Thumbnails that Windows or another program makes (EPS, HEIC, fonts, archive covers) stay sharp when you enlarge the icons, instead of a small one being stretched (#1377)
- "Send to" always copies, as in File Explorer: files sent to a folder shortcut on the same drive or network share were moved there
- Home keeps its favorites when the sidebar shows them all as a list; they were gone (#1602)
- Enter confirms a permanent delete also while Shift of Shift+Delete is still down (#1609)
- Extracted files and folders keep their own modification dates from the archive instead of the time they were extracted (#1544)
- "Share" in the Windows menu opens the share panel; it failed with "invalid window handle"
- Online-only files in OneDrive show their thumbnails, without being downloaded; 0.13.0 never asked OneDrive for them (#1626, #1317)
- Files opened together go to their program in one call again (a player gets one playlist), and a blank disc handed to File Explorer stays there; neither worked since it was added
- A copied problem report always fits in a GitHub issue: the oldest log lines are left out when it is too long, while the saved file keeps them all (#1584)
- The spreadsheet preview shows a sheet's borders, fill colors, font colors and styles, alignment, wrapped text and number formats, and hides the gridlines when the sheet does (#1402)
- Searching the whole computer works when one of its drives can't be read, such as a protected system partition: the other drives are indexed as usual, and Arke no longer keeps starting over, using the processor and disks all the time (#1499)
- Turning off "View" in the context menu settings now also hides "Sort by" in the folder's right-click menu (#1372)
- Shift+right-click now also shows the menu items you turned off in Settings › Context menu (#885)
- Folder menus in the sidebar, on Home and in the address bar now show the items of "More options" directly when Shift is held or Settings › Context menu is set to, pinned commands included (#885, #1538)
- A USB disk plugged in while Arke is running now gets thumbnails without restarting Arke (#1380)
- Deleting files too big for the Recycle Bin on drives such as Google Drive now asks whether to delete them permanently, as File Explorer does, instead of stopping on "An unknown error has occurred" (#1132)

## 0.13.0 (2026-12-14)

### ハイライト

- **New file icons**: The common file types have a shape and color of their own, so you can tell them apart at a glance, even in a list. (#205, #908) <!-- media: file-icons -->
- **List view**: Names run down a column and on into the next, so hundreds of files fit on a few screens. Ctrl+Shift+5 switches to it. (#364) <!-- media: list-view -->
- **Each folder its own view**: A folder remembers its view, sorting, grouping and columns. (#309, #732) <!-- media: own-view -->
- **Faster network copies**: Many small files reach a network share several times sooner, and any copy can be paused. (#1218) <!-- media: network-copy -->

### 新機能

- Dates follow Windows' regional format (short and long date, and seconds when your time format has them), and a new setting shows every size in the Size column in KB like File Explorer (#467 #897 #1049 #1073)
- A folder's menu in the sidebar and on Home has "Open in new window" and "Open in split pane" (#940 #1024 #1048)
- A folder's right-click menu has Paste when the clipboard holds files, pasting into that folder (#1087)
- A drive's menu in the sidebar and on Home has "More options", with the items Windows adds to a drive's menu, for tools like WizTree (#1056)
- A locked BitLocker drive has an Unlock button where its contents would be: it shows Windows' own dialog and opens the drive once it is unlocked (#623)
- With the window maximized and the tabs in the title bar, a click at the very top edge of the screen opens the tab below it- The search panel shows the key that picks each scope (this folder, subfolders, this PC) under it, as they are set in Settings- Optical drives are listed after the other drives (#1100)
- Arke's dialogs follow Windows' "Automatically move pointer to the default button in a dialog box" mouse setting: when it is on, the pointer moves to the default button as a dialog opens
- Opening a locked BitLocker drive from another folder, or from This PC, now lands on that drive's own page with its Unlock button instead of staying on the previous drive, and a locked drive wears a padlock on its icon in the sidebar and on Home (#623)
- Copy path can write paths in quotes, as they are, or with forward slashes, in Settings › Context menu (#408 #391)
- A new "Invert selection" command in the command palette, which you can give a shortcut in Settings (#879)
- The SFTP key file box has a Browse button (#1011)
- The status bar shows when the selected item was modified and created
- Shift+right-click shows the whole Windows menu at once, without opening More options- Backspace can be recorded as a shortcut in Settings, and each command's keys are taken away with the × on its row (#891)
- Ctrl+drag within the same folder makes a copy beside the files, named "name - Copy", as File Explorer does
- The taskbar button shows the progress of running file operations (#895)
- Home can hide the recent files, and the folders you visit and the commands you run can each stop being remembered, next to the search history switch (#710 #1021 #977)
- A folder's menu in the sidebar and on Home has "Copy", which copies the folder itself to paste elsewhere, next to "Copy path" (#774)
- The Favorites heading's right-click menu has "Show all as list", which shows every favorite as a compact row instead of a tile, and folders pinned to Quick Access in File Explorer now join the list instead of filling the tiles (#924 #829 #486 #522 #1075)
- A single file can be added to the favorites from its right-click menu: it shows as a row of the favorites list in the sidebar, and clicking it opens the file (#348 #375)
- Network drives show their free space and usage bar in the sidebar and on Home like local drives; they are asked in the background, and one whose server doesn't answer within a few seconds just shows no bar (#939 #863)
- In the icons view, Arke's file type icons carry the icon of the app that opens them in a corner, so you can tell which program a file opens in; archives File Explorer opens itself get none (#205 #518 #769 #981)
- Back, Forward and the sidebar's collapse button can be hidden from their right-click menu or the layout editor, and with everything in the sidebar's top-left row hidden the row goes away instead of leaving an empty strip (#948)
- The Recycle Bin and the Shelf are sections of their own in the sidebar, which can be moved, hidden or collapsed like the others; hiding the favorites no longer takes the Recycle Bin with them (#1026)
- The pictures on a folder's icon are bigger, and a folder of videos shows frames of its videos (#1001)
- A drive, the user folder, a cloud folder or a WSL distribution can be hidden from the sidebar on its own with "Hide from sidebar" in its right-click menu, and brought back from "Show hidden items" in the sidebar's menus (#670 #688 #855 #947 #376)
- Each folder also remembers its grouping and where its folders go, and a folder you never set takes its view, sort and grouping from the nearest folder above it that you did (#309, #478, #905, #964, #999, #1039, #1113)
- Group items by another column than the one they are sorted by ("Group by" under Sort), with folders as a group of their own if you like; a group header's right-click menu collapses or expands every group at once (#402, #1040, #995, #489)
- Column widths, their order and which columns show are remembered for each folder, instead of changing every folder (#732)
- Folders that are mostly pictures and videos open in Icons, unless you picked another view there (#916, #1079)
- A favorite removed from its menu can be put back with Undo, and the Favorites heading's menu adds back Desktop, Downloads and Windows' other folders once they aren't favorites, wherever Windows keeps them (#1081)
- In a short window the tabs in the sidebar give way to the places above them: with no room for two, they stack into one card that shows how many there are. The wheel over the card turns through the tabs without switching, a click switches to the one shown, and the arrow under it lists them all. Tabs on a row of their own get the same "All tabs" list once they don't fit
- Arke is now in Thai. It follows the Windows display language, or pick it in Settings.
- Arke runs on Linux, as a preview in release candidates: X11 and Wayland, a tarball that installs per user with install.sh and updates itself, and .deb, .rpm and Arch packages
- Linux: the background service for whole-computer search (Settings › Search › Live updates) comes to Linux: it follows each local disk as a whole from boot on, btrfs subvolumes included, so changes made while Arke is closed are found as soon as it opens, without walking the disk again; each user hears only of folders they can open. On NixOS, the module of Arke's flake turns it on (programs.arke.searchService)
- The preview pane's details show a video's frame rate, such as 29.97 fps, under its bit rate
- Copying to and from Windows network shares is much faster: many small files are copied four at a time (2,000 small files in about 14 s instead of 75), and files that aren't compressed already are sent compressed when Windows supports it, so text, code and disk images go across a slow network in a fraction of the time
- A List view, as in File Explorer (Ctrl+Shift+5, or List in the view switcher): small icons and names run down a column and on into the next, so a folder of hundreds of files fits on a few screens; it scrolls sideways, the mouse wheel too, and Left and Right move between the columns (#364)
- A folder you have no permission to open now offers "Get access permanently…", like File Explorer's Continue: after administrator approval your account is added to the folder's permissions and the folder opens. Windows' own folders, which File Explorer can't open either, say so instead (#1069, #1085)
- A running copy, move, delete or extraction can be paused and resumed from its card in the operation list or its progress toast, and the time left leaves out the pause. Only large copies on the same drive still wait for each other: a delete, or a small copy, starts at once instead of waiting for the job before it to finish (#1218)
- File icons are drawn anew so types can be told apart at a glance: archives, videos, music, pictures, programs and more have a shape of their own; source code, PDF, CSV and scripts say what they are even in a list; zip, rar and 7z differ in color. Types Arke doesn't know show their extension (#205, #908)
- Edit layout chooses where the tabs go in one place: the sidebar, the title bar or a row of their own. The title bar can be picked with the tabs in the sidebar too, and the tabs move between the sidebar and the top without leaving the editor (#388)
- With "Calculate folder sizes" off, nothing walks a folder until you ask: the preview pane's size says "Calculate", and when the selection has folders the status row says how many its size leaves out, with "Calculate size" to work out just those (#991)
- Online-only cloud files show a thumbnail without being downloaded: OneDrive's come from OneDrive, as in File Explorer, and other sync clients' from the thumbnails Windows already keeps (#1317)
- Right-clicking the Details column headers now offers "Size column to fit" for the column you clicked and "Size all columns to fit" at the top of the menu, as in File Explorer (#1398)
- A WebDAV server that sends a file or a folder on to another server (such as a cloud drive behind a WebDAV front end) no longer fails with "HTTP 302": Arke asks once whether to go there, never sends your user name and password along, and remembers the answer for that location. Within the same server it follows as before (#1404 #381)
- Files on a WebDAV or SFTP server or a phone can be dragged to programs that only take files on this PC, such as media players, text editors and office suites: Arke downloads them when you let go, with a progress card you can cancel. Changes saved there stay in the downloaded copy, as with a file opened from the server (#1433)
- The common file types have a shape and color of their own, so you can tell them apart at a glance, even in a list. (#205, #908)
- Names run down a column and on into the next, so hundreds of files fit on a few screens. Ctrl+Shift+5 switches to it. (#364)
- A folder remembers its view, sorting, grouping and columns. (#309, #732)
- Many small files reach a network share several times sooner, and any copy can be paused. (#1218)
- Ctrl+numpad plus sizes every column of the Details view to fit its content at once, as in File Explorer; the column header's menu has it too as "Size all columns to fit"

### 修正

- A folder with its own icon, such as OneDrive, is drawn in the Icons view at the same size as the other folders instead of one size larger (#1249)
- Shortcuts (.lnk, .url) are shown by name alone even with file extensions shown, as in File Explorer- The collapsed sidebar opens over the content after a shorter rest of the pointer, and collapsing the sidebar no longer leaves an afterimage of its rows sliding over the content (#511 #520 #1046)
- Cursor (.cur) files now show a thumbnail (#1248)
- SVG files now show a thumbnail in the Icons and Photos views (#1246)
- Extracting some RAR5 archives on Windows 10 no longer stops partway: when Windows' tar can't pass the files along, Arke has it extract them itself
- The Recycle Bin's columns can be resized by dragging their dividers, like the Details view's, and keep the widths they are given (#1218)
- When the folder a pane shows is deleted or moved away, in Arke or by another program, the pane goes up to the nearest folder still there, as File Explorer does, instead of staying on a list that no longer changes. Each side of a split does this on its own
- The resident Arke's pipe for other programs and the integration API now only accepts you and the system, not other accounts on the same PC (#1278)
- Taking over Win+E no longer sets itself up again over and over when a program sends keys with a time of 0, which made every key look days late
- Nutstore's folder under This PC is called Nutstore again, not "1". (#1228)
- A new search in subfolders finds the items added since the last one, in the folder itself and below it, instead of only what was there before. (#1216)
- Deleting items for good from the Recycle Bin that only an administrator may remove, such as a folder from another account's bin, now offers to continue as administrator, as File Explorer does, instead of failing. The Original location column keeps the drive and the last folder of a long path. (#1218)
- Rebuilding the search index stops before it takes too much of the computer's memory: the current index keeps serving, and the rebuild is tried again an hour later.
- A program that opens `explorer.exe /select,` with a `file:///` address (Chinese names, `%2C` and `%3D` included) gets its item selected again, as in 0.9 (#1255)
- Search understands File Explorer wildcards: `*.*`, `*.png`, `report*`, `a*b` and `?` work in the folder's filter, in subfolders and across the whole PC (#1254)
- A selection box drawn far down a long Icons view takes the items under it at Windows scaling of 125% and 150% too (#1270)
- A portrait photo fills its picture area in the Icons view instead of being drawn at icon size (#1265)
- Deleting to a Recycle Bin no longer deletes older items for good to make room when the bin isn't really full: Arke could still count items that had left the bin without it seeing (for example, a bin emptied while Arke was closed), and the first delete then spent a minute removing items Windows would have kept. The bin is now checked before any room is made (#1163)
- A new or restored window no longer opens exactly on top of an open one: it steps down and to the right
- On a first run started on a folder, the welcome page opens in a tab beside the folder instead of replacing it
- Files without an extension are previewed by their content: pictures, PDFs, videos, sound, scripts and text
- Photo thumbnails appear sooner: they are made from the photo's built-in preview, and on hard disks large ones show that preview while the photo is read
- Building the search index on a hard disk is faster (about a third less time on a large folder tree)
- Deleting to a Recycle Bin that holds many items no longer stays on "Preparing..." while the bin is counted
- Linux: the Permissions column shows each item's permissions as `ls -l` writes them (rwxr-xr-x) and sorts by them; the packages tell software centers about Arke (AppStream), and an Arke installed with Nix leaves its updates to Nix
- Closing the last tab with a middle click no longer leaves an error line in the log: the release of that click reaching the window after it closed is expected (#1283)
- Dragging files out of Arke over another program's taskbar button, to drop them in that program once it comes to the front, no longer drops nothing: when the drag passes back over Arke on the way and comes back to it, Arke keeps following the pointer, hands the drag out again over the other program's window and sees the release (#1261)
- Linux: Arke's .deb, .rpm and Arch packages get updates through their package manager from Arke's own signed repositories (`install.sh --package` sets one up), and Settings › Updates says how to add them where they're missing; Arke has an official Nix flake; a problem report says where Arke was installed from; links in Arke (release notes, source code, reporting a problem) open in the browser
- This PC lists only the cloud folders File Explorer's navigation pane shows: one whose program took it off there (WPS with "show WPS cloud in This PC" turned off) no longer stays in Arke (#1238)
- Linux: whole-computer search keeps following changes on disks with more folders than the system lets a program watch: it watches as many as it may, says the rest updates daily, and no longer walks the whole disk again and again
- A pinned tab dragged into a split stays pinned: closing the other side no longer leaves its folder as an ordinary tab- A subfolder search takes the current folder's own items from the list the pane shows, so a copy just made there is found even before the whole-PC index has it (#1216)
- The progress message of a copy or move shows the time left and the speed on a line of their own, so the whole message reads in every language instead of being cut off
- Report a problem becomes Report a problem or suggest an idea: a separate button opens the idea form without the log, and a problem report no longer starts with a title prefix
- With full dates and the interface zoomed, the date columns are wide enough again, and the Recycle Bin's Date deleted stays on one line (#1304)
- Large icons draw folders, files and custom folder icons bigger and all the same size, as File Explorer does, and the drive rows under This PC in the sidebar get room for their usage bars (#1301)
- Deleting or emptying a folder that holds hundreds of thousands of files directly, as the Recycle Bin can, no longer runs out of memory (#1242)
- The box drawn while selecting with the mouse stays inside the file list when the list scrolls, instead of covering the tabs and the toolbar (#1313)
- Commands pinned from More options to the main menu show only where they are offered, so TortoiseGit's pinned commands no longer show in folders that aren't repositories (#1290)
- Pasting files copied in or out of a VMware virtual machine works, folders included. Inside the virtual machine, Arke shows how much has come over while VMware brings the files in, then copies them with its own progress; cancel and undo work as for any paste (#678)
- Cancelling a copy, move or delete that hangs on a drive that doesn't answer (a network drive gone quiet, a cloud drive such as RaiDrive) no longer leaves it "Stopping…" for good: Arke cuts short what Windows is waiting on, and if the drive still doesn't let go, the job shows as cancelled after a few seconds, the jobs queued behind it start, and quitting Arke no longer waits for it
- Typing a local path such as `C:\Windows`, a drive root or a network path in the path bar while a remote folder is open now goes to that location instead of a folder inside the remote one (#1343)
- Pasting files copied in a Splashtop remote session works, instead of failing with "The application called an interface that was marshalled for a different thread" (#1324)
- A mounted VHD or VHDX drive now has "Eject" in the sidebar and This PC menus, as in File Explorer; Windows may ask for administrator rights first, and Arke says the drive can be removed only once it is gone (#1326)
- Building the index for "Search this PC" no longer makes hard disks rattle for minutes: a hard disk is read one folder at a time, in order, and two partitions of one disk one after the other (#1329)
- Clicking a link to a folder several times in a row no longer opens File Explorer windows: with "Open folders in Arke" on, every click opens in Arke, however quickly they come (#1335)
- "Show in folder" from a browser's downloads no longer opens a File Explorer window next to Arke's: a folder File Explorer had to show because Arke was slow to answer no longer opens in Arke as well, and asking for the same folder several times in a row keeps opening it in Arke (#1336)
- Resizing the window by dragging its edge or corner drops fewer frames (#1340)
- Report a problem also says how Arke is installed and how much memory it uses, which antivirus products Windows Security lists and whether they are on, the antivirus file system filters, and each drive's type, file system, Dev Drive, BitLocker lock and free space, so you aren't asked for them again. Folder names, and by default drive labels, are hidden, and you see the exact text before it is sent
- Deleting an online-only file of OneDrive, Synology Drive or another sync client to the Recycle Bin no longer downloads it first: like File Explorer, Arke leaves what a sync client manages to Windows (#1213)
- Settings › Integration now says, under "Open folders in Arke", when Windows sends the taskbar's File Explorer icon straight to File Explorer on this PC (a change Windows rolls out per account), so the icon can't open Arke, and suggests unpinning it and pinning Arke instead (#1281)
- When the window gets narrower, the preview pane now gives up width first, down to its minimum, so the file list keeps room for all its columns; only then does the list shrink, and the preview hides when even that is too tight. The width you set for the preview is kept and comes back when the window widens (#1006)
- In Settings, the keyboard shortcuts are now a list for screen readers: each command is an item read with its current keys, Up and Down move between them, and Enter starts recording a new key- "Show hidden items" in the sidebar's menu now opens when the pointer rests on it, like the other submenus, instead of needing a click
- Folders in the sidebar's tree and favorites now have "More options" in their menu, which opens the full Windows menu for the folder, as drives already do, so you no longer have to open the parent folder first
- Renaming in the icon views shows the whole name on as many lines as it takes, the box growing down over the items below as you type, as in File Explorer; Details keeps the one-line box (#982)
- Under Mica and Acrylic, the sidebar and the top bar no longer show the wallpaper's gradient as visible bands: a grain too fine to see breaks up the steps, as Acrylic does (#1164)
- The shadow between the sidebar and the file list is softer: the dark strip along the list's edge is gone, and the list still stands apart from the sidebar (#1147)
- In the dark theme the current tab stands out from the others at a glance, in the sidebar and on top: its highlight is a little lighter and its outline clearer (#1150)
- The collapsed sidebar now opens over the content only when the pointer rests at the window's left edge, not anywhere on its icons, so reaching for an icon no longer pops it open (#1154)
- A folder with an icon of its own (set in its Properties, or by desktop.ini) shows it in the Favorites list in the sidebar too, as on its tile and in File Explorer (#1162)
- The drives under This PC in the sidebar sit more calmly among the folders: a drive's name lines up with its icon as a folder's does, its usage bar is a thin line just under the name, and its row is a little shorter
- The sidebar and the Settings categories now collapse alike: dragging the sidebar's edge most of the way in collapses it to its icons, and dragging the icons' edge opens it again; in a narrow window, resting the pointer on Settings' category icons shows their names over the page, and the categories' rows match the sidebar's (#772)
- Arke's icon sits level with the other icons on the taskbar and in Start: it was drawn low on its canvas and looked a step lower and smaller. The small icon's wing is a little deeper too, so it doesn't fade into a light taskbar (#1012)
- Settings › Appearance › Background tint has "White files area", which draws the file list in pure white in the light theme instead of its near-white over the window material
- For a file it has no preview of, the preview pane now shows the icon the file list does, large: a program shows its own icon, as in File Explorer (#1138)
- With the window maximized, the list's scrollbar can be grabbed at the very right edge of the screen, so flinging the pointer there is enough (#1141)
- When Arke crashes, its log now lists the calls that led there and, for a memory error, the address it touched, so a crash can be traced from the log alone. Each release also includes the symbol files (.pdb) that turn those addresses into function names- In the icon views, the space left over beside the icons now goes between them instead of to both sides, so the grid starts where Details rows start and its margins stay narrow, as in File Explorer. Grouped icons sit a little tighter: each group's heading is closer to the row above
- Pictures on a drive opened by its extended path (`\\?\Z:\`) get thumbnails like any other drive when it is local or when thumbnails on network locations are on (#1317)
- Archives show the thumbnail a program's provider makes for them, such as ArcThumb's covers for comic and e-book archives, as in File Explorer- Icon files (`.ico`) show the picture in them in the Icons and Photos views, like other pictures- On a network location with thumbnails off, the photo wall shows each picture's icon and name instead of blank tiles, and the "Thumbnails on network locations" setting is found by searching for NAS, share or network drive (#1387)
- With the search service, Search this PC keeps saving where it left off even while a drive is busy, so the next start catches up on what changed while Arke was closed from there, instead of from the same old point every time (#1389)
- HEIC, HEIF and AVIF pictures show a thumbnail and a preview when Windows has a provider for them (the Store's HEIF extension, or a program such as Icaros), as File Explorer shows them- A PDF in the side preview is sharp again when the details are folded away or the boundary is dragged lower: the page is now rendered for the room it is drawn in instead of being stretched (#1397)
- The collapsed sidebar keeps the icons of Downloads, Documents, Pictures, Music and Videos in Favorites, and a favorite's own folder icon (#1400)
- Spreadsheet previews use the sheet's own column widths and row heights, and show bold cells in bold, instead of one size for every cell- Grouped by name, Chinese file names now go under the first letter of their pinyin (报告 and 報告 under B), next to the other names of that letter, instead of all falling into "Other". Full-width letters and digits go under their letter or 0–9 too (#1403)
- With "Hide file and folder names" on, Report a problem now also hides the names of files and folders on every drive in the log it includes (`D:\***\***`), not only those in your user folder; Windows' own folders stay. The log also notes drives that are slow to answer, to help track down freezes- Arke in the background no longer closes without a word when a protected program it may not watch opens a window. Until it was started again, Win+E and folders went back to File Explorer (#1410)
- In the icons view, scrolling a collapsed group with thousands of items into sight no longer freezes the window (#1420)
- Files extracted from a RAR are now checked against the checksums in the archive. On Windows 10 some came out damaged without a word (programs that then didn't start); those are extracted another way now, and if a file still doesn't match, Arke says so and doesn't leave it behind (#1423)
- In a narrow pane the path bar keeps the current folder's name for folders right under a drive too, instead of showing "C: › …" (#620)
- A window that was maximized and then minimized when Windows shut down, or Arke was ended, opens maximized again, and a window opened while the disk is still busy after sign-in also takes its last position and size
- Fixed a way text, mostly Chinese and Korean, could turn into unrelated characters: it was drawn with another font than the one it was laid out with
- "More options", "Show hidden items" and "Add back default folders" in the menus of the sidebar and Home now open as submenus beside the menu when the pointer rests on them, as in the file list's menu, and "Copy path" there follows the format set in Settings › Context menu
- Dragging a box over files selects the ones under it far down a long folder in the Details, List and Columns views too, whatever the row height and display scale (#1449)
- Quick Look remembers the volume and mute you set for videos and audio files, also in other windows and after a restart (#1482)
- The cards and recent files on Home show the normal pointer when they open with a double click; the hand stays with "Open items with a single click" on (#1448)
- A BitLocker USB drive plugged in while Arke is open is listed right away, also while it is still locked, and shows its name and free space once it is unlocked (#1450)
- Short dates of this year put the day and month in the order of Windows' regional format, like the dates of other years: 04.12. rather than 12/4 with an English Arke on a Czech PC (#1494)
- Dragging files from one Arke window to another shows the cursor of what the drop will do (move, copy or shortcut), and it follows Shift, Ctrl and Alt (#1259)
- "Select an item when the pointer rests on it" now also works in the results of a subfolder or whole-computer search (#1275)
- A UTF-8 text or Markdown file with a few stray bytes in it is no longer previewed as garbled text, in the preview pane and in Quick Look (#1293)
- A portable device that fails to give a file's name no longer makes its folder fail to open (#1235)
- Apps added under "Open with" in Settings show their own icon in the menu, and a recommended app Windows gives no icon for shows its program's icon
- Windows' Properties window of a folder opens even when its menu can't be read or has no Properties item, as with the user's own folder on some PCs (#1188)
- A program's submenu that Windows lists twice in "More options" (Bandizip, for one) now shows once (#1284)
- Internet shortcuts (`.url`) show the icon they name, such as the game icons of Steam's shortcuts, instead of a generic one (#1286)

## 0.12.3 (2026-12-10)

### 修正

- Programs opened from Arke after it updated itself, or after installing it, no longer close by themselves (Firefox closed seconds later): Arke started by the installer now starts again like from the Start menu (#414)
- With "The last folder" as the start location, pinned tabs come back after closing and reopening Arke (#1107)
- Pasting files copied outside a virtual machine waits as long as they are still coming, also when the virtual machine writes them under another name first (#678)
- The date format setting shows the time now as an example, written the way your PC writes dates, instead of a fixed date
- The Arke mark in the top-left corner and the space around it drag the window too, so a window pushed mostly off the right edge can be pulled back (#1116)
- F2 right after clicking a favorite in the sidebar renames the favorite, as in File Explorer, when nothing is selected in the list (#1045)
- Run as another account, Arke's "System" theme follows the desktop it is shown on, Settings say that background mode doesn't apply then, and the Russian start setting reads correctly and is found by more words in every language (#1118)
- The font list in Settings has a scrollbar, like the other long lists (#1136)
- Ctrl+Up, Ctrl+Down, Ctrl+Home and Ctrl+End (and Ctrl+Left and Ctrl+Right in icon views) move the cursor without changing the selection, so items that aren't next to each other can be picked from the keyboard with Ctrl+Space (#1160)
- After Win+E opens Arke, releasing the Windows key no longer opens a launcher set to open on the Windows key alone, such as Raycast (#1143)
- Deleting to the Recycle Bin on a drive whose bin holds a great many items no longer stays on "Getting ready" while Arke counts the bin: the delete goes through Windows until the count is done, Cancel works meanwhile, and a count cut short by closing Arke goes on from there next time (#1163)
- Deleting a big folder such as `node_modules` for good no longer keeps the drive so busy that other programs stall: Arke deletes on fewer threads at once when more of them would only queue up on the drive, on all of them where the drive keeps up, and lets other programs' disk work go first (#1032)
- Arke no longer keeps you from moving, renaming or deleting a folder with "in use" because a tab or an expanded folder still shows a folder inside it (#1131)
- The first right-click after Arke starts no longer shows a program's commands twice under "More options", once as rows and again in its own submenu, as Bandizip's did (#941)
- A file inside a share's previous version (an `@GMT-` folder from Previous Versions) opens in its program instead of being taken for a folder (#1125)
- Extracting a RAR archive through Windows' own tar no longer fails when tar only warns about entries it passed on whole, and when Arke can't read the stream, the message says where it broke instead of listing tar's warnings
- Home shows the notices of what is done from it, such as a drive that couldn't be ejected from its card, which used to stay hidden behind it
- When a drive can't be ejected because a program is using it, the notice offers Retry and "Eject with Windows", which lets Windows ask whether to force it, as File Explorer's Eject does
- Files dragged in from another program, such as out of a zip folder in File Explorer, are no longer ignored when dropped right after typing in Arke (for example naming a new folder)
- Opening a network share no longer says it can't connect when the share opens fine, as on a PC whose firewall or proxy refuses Arke's own quick check of the server (#1161)
- While editing the layout, the Shelf no longer looks like it can be dragged on its own: it moves with Favorites, and dragging it did nothing (#1027)
- Renaming several items at once names them as File Explorer does: no numbers when no two of them share an extension, and otherwise numbers counted within each extension (#1173)
- A downloaded update has its signature checked again right before it is installed, also when it waited for a restart
- The background index service leaves out the same folders from its live changes as from its first listing, and sends only your own profile when it can't tell where profiles are
- WebDAV locations follow a server's redirects themselves, within the same server only, and never from https to http
- Remembered passwords for SFTP and WebDAV locations are saved for the location's scheme, user name, server and port, not the server alone. One saved before is kept for the only saved location on its server; otherwise it is asked for once more
- Items an SFTP or WebDAV server or a phone lists with a name that isn't one (empty, `..`, or with `/` or `\`) are left out, and deleting a folder on a server only ever goes into the folder itself
- Extracting stops with "disk full" before it would leave the drive without room, and an item that holds more than its archive says stops there
- Dragging the search box in the title bar moves the window on Home, the Recycle Bin and Settings too, as it does on a folder
- Maximizing or resizing the window on Home, the Recycle Bin or Settings keeps the title bar's search box centered, instead of where it was before
- What Arke just made, copied or moved into the folder shown appears there even when Windows doesn't report the change, instead of only after F5 (#1130)
- In grouped Icons view, a selection box drawn far down a long folder takes the items under it, not ones a row or more above (#1182)
- Stepping through pictures in Quick Look with the arrow keys keeps the one shown until the next is ready, with no blank or black flash between them (#1184)
- Updated the libraries SFTP sign-in uses to their latest fixes
- With "Expand folders in the list" on, the folders inside an expanded folder show their size in the Details view instead of a blank (#1193)

## 0.12.2 (2026-12-09)

### 修正

- The exe is about 3 MB smaller
- A command from the Windows menu still runs when another program's menu extension has crashed while the menu was open, instead of saying the Windows menu was closed (#949)
- Copying or moving a file over 4 GB to a FAT32 drive says that FAT32 can't hold it, instead of an error code (#1015)
- With "Open folders in Arke" on, `control fonts` opens the fonts page instead of Documents (#1003), and places Arke leaves to File Explorer, such as a phone's folders, no longer come back to Arke (#913)
- Screen readers: pressing Extract without a password goes back to the password field, and an error when removing Arke is read out
- "More options" on a file also has the app commands Windows leaves out of its classic menu though they are for every file, such as Bitdefender's scan, which only folders had (#809), or Kaspersky's and QQ's (#1047)
- Win+E should open Arke on more PCs where Windows sends it straight to File Explorer: Arke now also goes by the Windows key press it saw itself. If File Explorer still opens, the log says whether the E reached Arke (#34)
- Closing the last window or quitting during a copy or move no longer cuts it off and leaves a broken file: Arke finishes it, then quits (#1078)
- With Language set to System, Arke follows the Windows display language instead of the regional format. If those two differ on your PC, Arke's language changes; pick one in Settings to keep the old one (#1076)
- A folder you have no permission to open says so instead of showing an error number (#1069)
- SFTP locations can be signed in to with an RSA key file (OpenSSH or unencrypted PEM format, 2048 bits or more) (#1030)
- Arke run as administrator with another account's password keeps running as that account, instead of starting again as the one signed in (#1036)
- Custom folder icons and other icons no longer have a white edge (#1093)
- Drives hidden by the Windows policy (NoDrives) are hidden in Arke too, as in File Explorer (#1088)
- Sidebar sections placed below the tabs sit right under them instead of at the bottom of the window (#1091)
- Open in Terminal opens Windows Terminal even when its wt.exe alias is off, and PowerShell 7 before Windows PowerShell when there is no Windows Terminal (#1094)
- Deleting a folder with many subfolders for good, such as `node_modules`, is several times faster on an SSD: 60,000 files in 6,000 folders took 3 s instead of 21 on a test PC (#1032)
- Arke asks sync clients such as Nutstore far less often about the files in a cloud folder, which could keep them busy and slow other programs opening files there (#1059)
- Empty Recycle Bin and Restore all in the sidebar ask right where you are, instead of opening the Recycle Bin first (#1057)
- "Always keep on this device" and "Free up space" work on files with very long paths (#1010), and are tried again for a moment when the sync program refuses (#1035)
- A copy Windows is still finishing says "Finishing…" instead of "100% done" (#1058)
- The right-click menu leaves out a program's submenu when everything in it is already in the menu beside it, such as Bandizip's (#941)
- Renaming a tile in the sidebar no longer moves its icon, and clicking anywhere else keeps the new name (#1045)
- Favorites no longer go dim when you scroll over the sidebar (#1055)
- Phone folders with many files open much faster, and photos and videos on a phone show thumbnails (#1009)
- Images and PDFs that Arke can't make a thumbnail of show the one Windows or an installed thumbnail program makes (#751)
- Files dragged out of a WeChat chat no longer arrive read-only (#482)
- The arrow on shortcuts is as small as in File Explorer on medium and larger icons (#851)
- Excluding a folder from the search no longer stops it: the index keeps answering while it is updated, and the list of busy folders in Settings stays where it is
- The progress message of a copy or move shows the time left first, so it is never cut off, and clicking it opens the list of file operations
- Appearance settings are clearer: the accent color's name is beside the title instead of next to Custom (#957), and the background tint that matches the files area says so (#960)
- Pictures and icons drawn larger than they are no longer have a faint line along their edge
- Settings › Search finds folders to exclude by name: type part of it and pick the folder, or paste a path
- Network locations that point to a whole server show up in the sidebar and open to its shares (#938)
- Pasting files copied outside a virtual machine waits until they have arrived instead of failing (#678)
- A shield in the title bar shows when Arke runs as administrator, and says why folders then open in windows of their own (#955)
- Closing Arke no longer leaves an "Invalid window handle" error in the log (#934)
- In Simplified Chinese, a new text file's name no longer has a space in it (#921)
- A file's right-click menu no longer has Windows' "Add to Favorites", which adds it to File Explorer's Home and not to Arke's favorites (#666)

## 0.12.1 (2026-12-08)

### 修正

- The right-click menu no longer shows the same thing twice: Windows' New and Open in Terminal leave More options, where Arke's menu has its own, and a program that adds one row two ways shows it once. New now also has the types Store apps add, such as Paint's bitmap image, and New › Shortcut opens Windows' wizard instead of leaving an empty shortcut (#702) (#853) (#941)
- Closing a window gives its memory back. Each window closed with its close button or Alt+F4 used to keep about 30 MB of memory and 90 MB of graphics memory for as long as Arke ran in the tray (#986) (#658)
- Previewing a text file with very long lines, such as a JSON file on a single line, is smooth (#951)
- Smaller fixes: files dropped on a folder in search results go into that folder; a copy pasted beside the original is selected; Esc cancels a drag with Ctrl held; Shift+Left and Shift+Right extend the selection in the icon views (#990); renaming with extensions hidden drops spaces typed at the end (#998); the window can be moved while a question is open (#996); the sidebar's buttons no longer run into the tabs on top (#985); Settings shows Win+E as off while Arke doesn't open folders; a slow start no longer opens a second window (#933)
- Deleting to the Recycle Bin first checks that your folder in it really is yours, not a link or another user's, and otherwise leaves the delete to Windows. This matters on a PC several people use
- Moving and copying to and from SFTP and WebDAV servers is safer: files whose names are the same on Windows (A.txt and a.txt) all arrive under names of their own, a file being replaced stays until the new one is complete, and a moved folder is only deleted once everything in it has been copied
- arke --restore-explorer works from a portable copy too, for when the Arke that opened folders was deleted
- Arke opens a window faster while it runs in the background: it goes back to full speed as soon as a window is asked for (#933)
- Canceling a copy or move stops it right away, also in the middle of a big file (#1005)
- A network location that holds a shortcut to itself opens, instead of jumping back and forth between two folders (#1007)
- The log uses your PC's time instead of UTC, and says why Win+E went to File Explorer (#34)
- Files that security software keeps Arke's fast copy from reading are copied by Windows instead, before Arke asks for administrator permission (#993)
- The Fast copy setting says what it does (#961)
- Screen readers hear each choice in the dialog for names already taken, and that Continue starts the copy or move
- Split archives open: .7z.001 and .zip.001 sets, and .zip with .z01 parts

## 0.12.0 (2026-12-07)

### ハイライト

- **Layout editor**: In the new layout editor you drag the pane bar's buttons and the sidebar's sections right on the window. What you hide can always be brought back. (#521, #614, #646, #648) <!-- media: layout-editor -->
- **Photos view**: A new Photos view (Ctrl+Shift+9) lays pictures out in close columns at their own shapes, none cropped. (#289) (#962) <!-- media: photo-wall -->
- **New languages**: Arke is now also in Russian, French and Korean, following the Windows display language or your choice in Settings. (#877) (#906) (#631) <!-- media: languages -->
- **A new Settings**: Settings is now eleven tidier pages that mark what you changed, with a ↺ to put each back. <!-- media: settings -->

### 新機能

- The integration API has a new `search` command: scripts and launchers can search the whole computer with Arke's own search syntax and get the matching paths back, in the order This PC search lists them (#432).
- A tab's right-click menu has "Close tabs to the right" (with the tabs in the sidebar, "Close tabs below") and "Close duplicate tabs", which closes tabs showing the same folder as an earlier tab, keeping the first of each (and the tab you are on); pinned tabs stay open with both. Closing several tabs in a row with the mouse on the tab strip keeps the other tabs' widths until the pointer leaves the strip, so the next tab's close button is right under it. A pinned tab can be given a name of its own from its right-click menu (Rename): it shows instead of the folder's name, is kept with the pin, and an empty name brings the folder's name back. Hovering a pinned tab shows its full name, and a screen reader reads it as pinned. (#457) (#440) (#488) (#873)
- Settings' default view for new tabs now offers extra large, large, medium and small icons as well as Details and Columns (#477)
- A Dimensions column for the Details view, off by default: right-click the header (or use Settings) to show each picture's width and height, such as "4000 × 3000". It can be sorted by pixel count, and the sizes are read in the background from the pictures' headers, only for the rows you see (#151)
- A new switch in Settings › Context menu puts the items Windows and other programs add in the main menu itself, under a line, instead of inside "More options": Arke's own rows show at once, empty rows hold the place of the others while they are read so the menu doesn't jump, and the first time a strip at the top says they can be pinned. "More options" now also has the commands apps add only to Windows 11's new context menu, such as an antivirus's "Scan", and no longer repeats Windows' "Open in Terminal", which Arke's own menu already has; context menu commands you blocked for File Explorer (under Shell Extensions\Blocked, as context menu tools do) stay out of it too. As in File Explorer, it lists Windows' Shift-only commands, such as "Open command window here", only when the menu is opened with Shift held (a right click or Shift+Menu); Shift+F10 opens the usual menu. (#809) (#702) (#731)
- The preview program for Space has a new "Message on selection change" setting: while its preview is open, moving to another file sends that message to the program's pipe (with the new file as `{file}`), so the preview follows the selection.
- In the icons views (medium icons and larger), a folder that holds pictures now shows the first two of them tucked into its icon, as File Explorer does. Only local disks are read, and nothing changes with "Show thumbnails" off. (#324) (#705)
- More files show a thumbnail: EPUB books show their cover, very large images (such as a 70 MB PNG) a thumbnail instead of a plain icon, and files of types Windows has a thumbnail provider for, such as macro-enabled Word and Excel documents, Visio drawings and fonts, their thumbnail in the icons views as in File Explorer; a file Windows makes none for keeps its icon. (#748) (#824) (#777)
- With the background service installed, searching This PC finds files and folders inside OneDrive and Dropbox, online-only ones included, without downloading anything. Global search no longer lists a folder again on every change inside it: a huge folder a program keeps adding to (hundreds of thousands of files) is looked over about once a minute instead of every few seconds, which ends the constant disk activity and the memory going up and down, and new files there are still found right away. Settings › Search now shows an index status: how many items each drive holds, when it last changed, and the folders that changed the most in the last hour, each with a button to leave it out of the search. (#827) (#884)
- Arke is now also in Russian, French and Korean, following the Windows display language or your choice in Settings. (#877) (#906) (#631)
- In the layout editor the file list dims, every region you can arrange gets an outlined, labelled area, each navigation button can move between the sidebar's top row and the pane bar, and, with the tabs on top, two pictures choose whether the tab strip goes into the title bar. Hidden items stay faded where they were and come back with a click, and a red bin hides what is dropped on it and says what it can't take. Done keeps the changes, Esc or Cancel puts everything back, and Reset all puts the whole layout back. Open it with the pen beside Refresh, "Edit layout…" in a pane bar button's menu, or "Edit layout" in the command palette; it works from the keyboard too.
- In the new layout editor you drag the pane bar's buttons and the sidebar's sections right on the window. What you hide can always be brought back. (#521, #614, #646, #648)
- In the layout editor the pane bar shows every button in its place and can be previewed as it looks with nothing selected, with files selected or in split view, both panes of a split tab show, dragged items look like themselves while the rest slide out of the way, and pointing at an item names it right under it. Without the editor, right-click a pane bar button for Move left, Move right and Hide, or a sidebar section's heading (the tabs included) for Move up and Move down, or press Shift+Alt with Left or Right, or Up or Down, on it; sections moved below the tabs get a list of their own under them. Back, Forward and Refresh can move from the sidebar's top row to the start of each pane's bar, where each pane's buttons go through its own history: right-click Back or Forward and choose "Move to pane bar" ("Move to sidebar" brings them back), and Refresh can be hidden from its right-click menu. A hidden button's keys and menu commands still work; hidden buttons come back from "Show hidden items" in the pane bar's right-click menu and hidden sections from the same item in the sidebar's right-click menus, which replaces the check boxes in Settings › Sidebar and Home, and "Reset pane bar" and "Reset sidebar sections" put them back as they were, with Undo. Settings › Appearance has Edit layout, Reset layout (with Undo) and the items hidden from the toolbars and the sidebar, each with a Show button, and "Edit layout…" is also on the right-click menu of the sidebar's empty space, the tab strip's empty room and the whole pane bar; Reset all in Settings keeps your arrangement. With the tabs on top and every sidebar section hidden, the sidebar goes: Settings moves to the title row and the navigation buttons to the pane bar, Home's included. (#614, #646) (#521, #648) (#707)
- Typing in the file list with a Chinese, Japanese or Korean input method now jumps to a matching item, as in File Explorer: what you compose shows in a small box under the selected item, and the text you commit selects the first item whose name starts with it.
- Shift+Alt with the arrow keys moves a favorite on Home or in the sidebar, or a pinned command in Settings › Context menu, to where the arrow key alone would go: one place, or a row up or down among Home's cards. Shift+Alt+Home or End moves it to the first or last place. The keyboard stays on it and screen readers say its new place. In Settings › Context menu, the pinned Windows commands and the "Open with" programs can also be reached with Tab and removed with Delete, as their Remove button does; the keyboard goes on to the next row. (#836)
- A folder's right-click menu and the command palette now have "Open in split pane", which opens the folder in the other side of the tab and splits the tab first when it isn't split; the command has no key until you give it one in Settings
- A file's right-click "Open with" is a submenu, as in File Explorer: the apps Windows offers for the file's type, the apps you added in Settings, then "Choose another app"; it keeps its access key, and Windows' own "Open with" no longer repeats under "Show more options". A folder's "New" lists what File Explorer's does: Folder, Shortcut (Windows' shortcut wizard) and every file type your programs add, such as Word documents or Excel workbooks, and the new file starts renamed, as the text document always did. The menu's letters match File Explorer's: Open with H, Copy path A, Add to favorites Q, Open or Show in Windows File Explorer X everywhere, and in "New" Folder F and Shortcut S; Add to shelf moved to L. Like in File Explorer, the row of Cut, Copy, Rename and Delete buttons is at the top when the menu opens downward and at the bottom when it has to open upward, so it is always next to the pointer. The pins beside commands pinned to the top of the menu show only on the row under the pointer or the keyboard, instead of a column of pins down the menu. (#821) (#735) (#702) (#671) (#822)
- Paste with a picture or text on the clipboard (and no files) now makes a new file in the folder: a .png for a picture, a UTF-8 .txt for text, named after the date and time (#675)
- The address bar now ends in a ⌄ button (also Alt+Down or F4 while typing a path) that lists the last 20 folders you visited or typed, newest first, each once, with a row to clear them
- In the Photos view the bar on top shows the month you are in and opens a list of months to jump to, the years come up along the scrollbar while scrolling, Ctrl+wheel sizes the pictures, renaming, deleting or adding pictures only moves the column they are in, and the view and picture size are remembered per folder (#289)
- A new Photos view (Ctrl+Shift+9) lays pictures out in close columns at their own shapes, none cropped. (#289) (#962)
- Text in the preview pane and in Quick Look can be selected with the mouse (drag, double-click a word, Shift+click) and copied with Ctrl+C or a right click: text and code files, Markdown, and the text of Word documents and slides. The Markdown preview and Quick Look also draw the pictures a file refers to by a path inside its own folder (`![](img/a.png)`, `<img src="a.png">`); web pictures, paths that leave the folder and missing or oversized pictures still show their description. The preview pane shows the size of a selected folder, everything inside it, worked out in the background ("Calculating…" meanwhile) even when "Calculate folder sizes" is off, and the details under it can be folded away with the button beside "Info", so the preview fills the pane; Arke remembers the choice. (#273) (#554) (#180)
- The General card of the Properties window now lists a picture's dimensions and where a symbolic link or junction points, and the two columns of cards are balanced so the shorter one doesn't leave an empty space. In Properties, "Change..." next to "Opens with" now lets you choose the default app for that file type, like File Explorer, instead of opening the file. (#830)
- Quick Look now plays audio files as it does videos, with a bar for play and pause, the position and the length, and its window can be resized by dragging its edges: Arke remembers the size, and a double click on an edge puts that side back to automatic. Left and Right now always go to the previous and next file in every view, as in Windows Photos (Up and Down still move by row in the icons view), and the hint at the bottom says so; moving to another file with the arrow keys tells screen readers its details (type, size), as when Quick Look opens, not only its name. The list of items Quick Look shows for a folder can be clicked: it closes Quick Look, enters that folder and selects the item, as the preview pane's list does. Quick Look is also a command in Settings > Keyboard shortcuts, with Space and Shift+Space as its default keys; clear them there to stop Space from opening Quick Look. (#546) (#795) (#508)
- Camera raw files (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 and more) show the preview they carry as their thumbnail, in the preview pane and in Quick Look, with the camera and exposure, without any raw codec installed (#333)
- The Recycle Bin works more like a folder: its items show thumbnails and file icons like files elsewhere, can be selected by dragging a selection rectangle from empty space, and can be dragged to a folder (in a tab, the sidebar or the desktop) or cut and pasted into one to restore them there, as in File Explorer. It answers the keys a folder does: Home, End, Page Up and Page Down move through its items, Shift+Delete deletes permanently (with the same confirmation), its item menu has access keys (D for Delete permanently, with Shift too), and in its confirmation Left and Right move between the buttons and Y or N answer it. The Recycle Bin row in the sidebar has "Empty Recycle Bin" and "Restore all" in its right-click menu; both ask first, as the buttons on the page do. Emptying it right after deleting files waits a moment for files the system is still holding instead of reporting "access denied", says how many items were deleted and how many couldn't be, and tells you to try again in a moment when one is still in use. (#372) (#812) (#739) (#795) (#844) (#679) (#899)
- A search result's right-click menu has "Open file location" (this tab, with the item selected) and "Open file location in new tab"; with results from several folders selected, the new-tab one opens each folder in its own tab, up to 8 (#487) (#695)
- Settings › Appearance has three theme tiles (Light, Dark, System) with "Dark style" under them choosing which dark theme Dark and System use, a row of round accent swatches with "Custom" opening the hue strip and color code, and one "Window background" card for the material and tint. Changed settings can also be put back from their right-click menu, a whole page with "Reset this page", or everything with "Reset all to defaults" in General, which asks first and can be undone; favorites, the context menu, shortcuts, search exclusions and how Arke works with Windows (opening folders, Win+E, the Start menu, starting at sign-in, running in the background) are kept.
- Settings is now eleven tidier pages that mark what you changed, with a ↺ to put each back.
- There is now a "Show or hide file name extensions" command: find it in the command palette, or give it a shortcut in Settings > Keyboard shortcuts (it has none by default). (#880)
- Clicking the item count in the status bar now shows the folder's size: the files in it first, then the total with its subfolders once it is worked out in the background. Click it again to hide it. (#775)
- With the tabs on top, the tab strip can sit in the title bar: the tabs, "+" and the Workspaces button share the row with the window buttons, the search moves into the path box (its magnifier or Ctrl+F turns it into the search box), an "All tabs" list shows once the tabs no longer fit, and the button that moves the tabs back to the sidebar is on the title row. Back, forward and refresh can sit at the start of the title bar too. There the tabs keep their normal width instead of shrinking beside a wide empty gap, and Settings, Home and the Recycle Bin draw their search box where a folder tab's path box is; otherwise the pages' search box sits where a folder tab's is, as wide, so switching tabs leaves it in place.
- Up in a drive's root (C:\) now opens Home with the keyboard on that drive, so a screen reader says where you landed, and the Up button is no longer off there. New "Go to Home" command in the command palette, which you can give a shortcut in Settings › Keyboard shortcuts. (#878)
- The setup guide is now a welcome page, the first tab on Arke's very first start, with what most people want already picked: one Get started applies it all (File Explorer's habits, the look, your Quick access folders as favorites; nothing changes in Windows unless you pick it) and the tab turns into Home, while Customize shows every choice on the same page, now with where the tabs go. Settings › About and updates › Welcome page opens it again.
- What's new now leads with a version's highlights as cards, each with a picture, and folds the other new features and fixes under them, with how many there are. It opens by itself only after an update that brings highlights (also when it skipped the version that had them); after other updates a notice in the corner says Arke was updated and opens it.
- Workspaces are easier to find: a tab's right-click menu and the Tabs heading's menu have "Save tabs as workspace…" and list the saved workspaces, each opened with one click. A new workspace is named after its tabs ("Downloads + 2") instead of "Workspace", and can still be renamed; a saved one can be updated with the tabs open now with "Update with current tabs", next to Rename and Delete on its row in the Workspaces panel, and the toast offers Undo, but workspaces still never change on their own. A saved workspace also remembers which folders were expanded in the Details list ("Expand folders in the list") and expands them again when it opens. (#445) (#760)

### 修正

- A file moved from the desktop into a folder in Arke no longer leaves its icon on the desktop, and File Explorer windows and the desktop now update right away after Arke moves, copies, deletes, renames or creates items itself (#831)
- Settings › About and updates: "What's new in this version" and "Show what's new after updating" now sit right under the update card, and the latter's description says it opens a tab only for versions with highlights; the download route, settings file and removal are plain rows under "Network and file locations", and the last-checked date is written the way the file list writes dates in your language. In Settings › Browsing, "Status bar under the list" is a row of its own instead of a line under "Show check boxes".
- The "Windows" accent color is now the one Windows Settings shows, not a darker mix of it, and follows along when it changes with the wallpaper. (#958)
- The Browser Back and Browser Forward keys, and the back and forward gestures of mouse and gesture software, now go back and forward like Alt+Left and Alt+Right (#472)
- Pasting from a clipboard manager's history (such as Ditto or CopyQ) now works in Arke: the item is pasted into the focused text box or the file list instead of nothing happening.
- You can now drag a selection rectangle from empty space in the column view's current column to select several items. (#797)
- Holding Ctrl and then dragging one of several selected items copies all of them, as in File Explorer, not only the one under the pointer.
- Copying files is visible now: the copied items flash briefly. Cut items stay faded in the column view's left column too, after you open a folder next to them
- "Extract to name\" no longer adds a second folder when the archive is already a single folder: its contents go straight into "name\". RAR sets named with WinRAR's "last number + 1" rule (such as `name.1.rar` and `name.2.rar`) now extract with all their volumes, and on Windows 10, extracting a RAR, 7z or xz / bzip2 / zstd tar archive says Windows 10 doesn't support the format, instead of suggesting the file may be damaged; "Open with default app" next to it hands the file to the program Windows has for it. (#450) (#858)
- A file whose type Windows opens with Arke (a .7z set to open with Arke) now shows selected in its folder with a note, instead of Arke opening window after window until it hangs; and a request that keeps coming back between Arke and File Explorer within a few seconds is left alone
- A recent file on Home now has "Remove from recent files" in its right-click menu, as in File Explorer: it takes the file off the list at once. (#696)
- The icon view now centers its grid: the space left of the first column of icons equals the space right of the last one, instead of about 5 px on the left and 30 px on the right. (#854)
- The input method's candidate window shows under the search box and the new tab box when typing starts in them empty, instead of in a corner of the screen. (#876)
- Desktop, Downloads, Documents, Pictures, Music and Videos show their own icons in the file list, also after you move them to another drive, instead of a plain folder (#915)
- Problem reports now include the log from before Arke last restarted and far more recent lines, so what happened a few minutes earlier is still there. On older Windows 10 builds, the log no longer gets an error line for every window that opens or closes, and error lines from the window layer now say which file they come from.
- A window that was maximized when you last closed Arke now opens maximized right away, without first appearing at the default size (#244)
- With "Select an item when the pointer rests on it" on, moving the pointer over another item while a context menu is open no longer changes the selection, so Delete and the menu's other commands act on what you right-clicked. (#935)
- In the dark theme, menus and dropdowns no longer have a black edge and a hard shadow but a soft shadow like dialogs, and with a background tint set, menus, dropdowns, tooltips and dialogs take on the tint too (#798)
- Network locations are no longer listed twice, and one you remove stays removed when you visit it again, until you type it in the address bar. (#250)
- Typing a Control Panel page as File Explorer shows it (for example `Control Panel\Hardware and Sound`), a `shell:` folder or a `::{CLSID}` object in the address bar now opens it in File Explorer; a page Windows doesn't list there says it couldn't be found, and folders keep opening in Arke (#504)
- The sidebar opened over the collapsed one now closes when the pointer leaves the window, instead of staying open. (#841)
- An operation waiting in the queue now shows its place in line, such as "Queued (2 of 5)". (#741)
- F2 renames a favorite, drive or network place in the sidebar, and a favorite on Home can be renamed with the sidebar collapsed and Favorites folded too. (#795)
- With "Show file extensions" off, renaming a file now shows only its name without the extension, and the extension is kept, as in File Explorer. Clicking another item while renaming keeps the selection on the item clicked; it used to jump back to the renamed one. (#663) (#874)
- In the Details view and the column view, dragging from the blank space of a row that isn't selected (after the name, between columns, beside the size) now draws a selection rectangle, as in File Explorer; selected items still move or copy when dragged from anywhere on their row, and any item does from its icon or text. (#917) (#871) (#973)
- Clicking inside Persian, Arabic or Hebrew text in the rename box, the Properties window, the search and address boxes now puts the caret where you clicked, and the caret is drawn where it really is (#868)
- Screen readers read file names as the list shows them: without the extension while extensions are hidden. (#880)
- With NVDA already running when an Arke window opens, it now follows the keyboard in that window from the start, reading each item as you move through the file list or Quick Look. Before, NVDA sometimes looked at the window a moment before Arke's screen reader support was ready, and then stayed silent while the keyboard moved.
- Dragging the search box now really moves the window, like the rest of the title bar; in 0.11 the window stayed put.
- Clicking into the empty search box now starts on the scope chosen in Settings › Search, just like Ctrl+F; the setting is renamed "Default search scope". (#896) (#833)
- Searching the subfolders and the whole PC ignores case as File Explorer does: "Heronite" now finds heronite.zip too
- Ctrl+Alt+Space adds or removes the item under the cursor from the selection, as Ctrl+Space does: use it where Ctrl+Space turns the Chinese input method on and off. (#944)
- Shortcuts (`.lnk` and `.url` files) now show the small shortcut arrow on their icon, as in File Explorer, at every icon size
- Recording a shortcut such as Ctrl+Shift+- now shows and announces the keys you pressed instead of the shifted symbol (Ctrl+_), and shortcuts saved earlier show the same way (#883)
- In a split tab the active side is easier to tell apart: besides its accent edge, its background is faintly tinted with the accent color
- Pinching on a precision touchpad now sizes the icons, as Ctrl+wheel does. (#825)
- A folder you delete or move in Arke now leaves the folder tree in the sidebar right away, and folders other programs create or delete in the folder you are viewing join or leave it too; other folders in the tree catch up when you expand them again. (#914)
- Digits in the interface now all have the same width, so names and numbers such as "202611" and "202622" line up like in File Explorer.
- The "Moved to Recycle Bin" notice (and other notices) now always closes by itself after its usual time, also when you delete several times in a row; it only waits while the pointer is on it. (#887)
- With automatic updates on, a found update now shows as one card that changes in place ("Found 0.12.0, downloading in the background 43%", then "Restart now"), instead of flashing "available" with buttons first. Turning automatic updates on checks right away, an update downloaded while Arke runs in the background with no window open installs at once so the next window is the new version, a test version newer than the stable release says when it switches over, and Settings shows when Arke last checked. Updating Arke also no longer asks you to update the search background service by hand every time; Settings only offers the update when the installed service is too old to work with this version.
- Win+E keeps opening Arke while it runs in the background, on PCs where Windows sends Win+E straight to File Explorer; before, it could go back to File Explorer after a while until Arke restarted (#34)

## 0.11.2 (2026-12-04)

### 修正

- In the Properties window, Tab and Shift+Tab move between the controls, Space toggles the Read-only and Hidden check boxes, and screen readers read them as check boxes with their state, "some" included (#795)
  
  When a file operation fails while the keyboard is in the file list, such as deleting a file that is in use, the keyboard moves to the error message's Retry or Close button and screen readers read the message; Esc goes back to the list, and F6 reaches an error message that is shown (#795)
- The menus of Home, the sidebar and the tabs now have access keys, underlined as in the file list's menu and told to screen readers, and pressing a letter runs its item. Quick Look's Open with button has a key too, Ctrl+Shift+Enter, and the buttons tell their keys. Tab in the View options panel goes round from the last choice to the first (#795)
- Screen readers can read the shortcut key (such as Alt+Enter) and the access key of each context menu item, as in File Explorer's menus (#795)
- The menus of the cards on Home, tabs, sidebar rows and the Back and Forward history take the keyboard when they open: the arrow keys, Home, End, Enter and Esc work in them, screen readers read each item, and the keyboard goes back to where it was when the menu closes (#795)
- Screen readers now read Quick Look (with the item's type and size) while it is open, and the Properties window as soon as it opens, instead of staying silent (#795)
- Screen readers and the keyboard: Enter on an item in the Recycle Bin opens its menu (Restore, Open original location, Delete permanently); the page shown when a folder can't be opened has the keyboard on Retry or Sign in, with Tab and the arrows between its buttons; Sign in no longer reads the message out again over the sign-in dialog; a restore or permanent delete that fails in the Recycle Bin puts the keyboard on its message (#795)
- NVDA's "read status bar" command (NVDA+End) now reads the item count and selection of the current folder (#795)
- With Arke installed for all users and "Open folders in Arke" on, programs running as administrator (such as Task Manager's "Open file location") open folders in Arke instead of failing with "Class not registered"; Arke still runs as you, not as administrator (#451)
- Programs running as administrator (such as Task Manager's "Open file location") now open folders in Arke for every copy of Arke, not only an all-users install: turning on "Open folders in Arke" asks once for administrator approval, and Arke still runs as you. Declined, only those programs keep using File Explorer, and Settings offers "Fix" to ask again; turning the setting off removes it again (#451, #629)
- After "Burn with File Explorer" on a blank disc, the windows File Explorer opens on that drive while it burns stay in File Explorer instead of being opened in Arke again (#470)
- A folder synced by a cloud provider such as Synology Drive keeps its own name in the favorites and under This PC, instead of showing the provider's name. (#801)
- Other programs' "Show in folder" no longer keeps failing with "Class not registered" after an Arke they used to start was moved or deleted: with "Open folders in Arke" on, Arke writes the registration they go through anew at every startup (#750, #793)
- In the "Some names are already taken" dialog, the keyboard starts on Continue, Tab reaches every button including each item's Keep both, Replace and Skip, and Enter and Space press them, so screen reader users can answer it (#795)
- Home, the Recycle Bin and Settings in the sidebar open as a folder does: Ctrl+click opens the page in a new tab behind, Ctrl+Shift+click or Ctrl+middle click in a new tab in front, and Ctrl+click no longer closes an open Settings. (#591, #787)
- Every control of the network drive dialog and the Workspaces dialog can be reached with Tab: their text boxes are Tab stops, Tab no longer gets stuck in the workspace name, and the rows of choices (connection type, drive letter, sign-in method) are each one stop whose arrow keys pick a choice. The Recycle Bin's confirmation takes the keyboard when it opens, so Enter, Esc and Tab work in it at once (#795)
- In compact density, the usage bar of the last drive under This PC in the sidebar is no longer cut off. (#673)
- Favorites' custom folder icons stay sharp in the sidebar while the Home or Settings page is open. (#761)
- Spaces can be typed again when renaming a favorite in the sidebar (#807)
- Filtering a folder in the search box ignores case: typing "Heronite" now finds heronite#2.0.0.zip
- Favorites on the Home page show a folder's custom icon, as they do in the sidebar
- Rename in a favorite's menu on Home works with the sidebar collapsed too, and F2 on a favorite on Home renames it. Collapsing the sidebar with Ctrl+B while the keyboard is in it moves the keyboard to the folder instead of losing it (#795)
- Typing in Home's search box now closes the search options under it, as it does in a folder, instead of leaving them covering the results
- The keyboard is no longer left on nothing, where Tab and the shortcuts stop working and a screen reader goes quiet: Esc in a sidebar row's menu goes back to the row; Back and Forward between a folder and Home or the Recycle Bin move the keyboard to what is shown; a button that turns gray while it works (Fix, Continue at the administrator prompt) keeps the keyboard; Stop and Unblock in the Properties window leave it in the window; Back to the setup guide's first step puts it on the guide. Should anything else still take it away, it goes to the nearest place that is still there. With the sidebar collapsed, Tab on Home and the Recycle Bin also reaches the page's search box (#795)
- The buttons along the bottom of the context menu (Cut, Copy, Rename, Delete) can be reached with the arrow keys and are read by screen readers: Down from the last item goes to them, Left and Right move between them, and Enter presses one. Up from the first item still goes to "More options" (#795)
- Right-clicking outside an open menu, including right next to its edge, now closes it and opens the menu for what is under the pointer, as in File Explorer (#600)
- When a right-click menu takes more than 5 seconds to read, the log now says which step it is stuck at and which extensions are involved. A kind of item whose menu was given up on is no longer read in advance, so a hung extension doesn't hold up the next menu as well (#726)
- The menus of Home, the sidebar and the tabs stay open when Ctrl, Shift or Alt is pressed on its own, as the file list's menu does, so pressing Ctrl to quiet a screen reader no longer closes them (#795)
- F6 on Home and the Recycle Bin goes round only what the page shows, instead of leaving the keyboard on the hidden folder view, and screen readers read the folder the arrow keys are on in the path bar's suggestions (#795)
- In the Properties window, the keyboard stays on the SHA-256 row while Calculate turns into Cancel and then Copy, and Tab keeps working after a button such as Unblock goes away (#795)
- With the sidebar collapsed, favorites show their folder's custom icon, as they do in the full sidebar (#808)
- In the Recycle Bin, the Menu key, Shift+Menu and Shift+F10 open the menu of the item the keyboard is on, and the arrow keys, Enter and Esc work in that menu, which screen readers now read (#795)
- Right-clicking anywhere in a text box (search, rename, address bar) keeps the selected text, so Cut and Copy in the menu act on it, as in File Explorer (#693)
- Right-dragging files within Arke or out to File Explorer shows the menu to choose copy, move or create shortcut when you let go, also in the folder they are in and in a folder of another tab (#667)
- Selected Arabic or Hebrew text in the search, rename and address boxes is now highlighted in full, including Select All (#692)
- With Subfolders or This PC as where the search box searches, the empty box no longer turns the list into empty search results: the list keeps the folder's files until you type, as in File Explorer, so Tab goes on from the box to the files (#795)
- Tab in the search box goes straight on to the file list, as in File Explorer, instead of stopping in the search options under it. Alt+Down, or Enter in the empty box, opens them (#795)
- Shift with the Menu key opens the context menu with the extra commands Windows shows only with Shift, like Shift+right-click (#795)
- Shift+F10 and the Menu key open the menu of the sidebar row the keyboard is on, the same menu its right click opens (#795)
- Resting the pointer on the maximize button shows Windows 11's snap layouts, and a double click on the title bar maximizes or restores the window on the first try, even right after the pointer got there
- In a split tab, a side in the column view no longer gets an empty preview panel beside its own preview column (#806)
- Unsplitting a tab keeps the side you are on and closes the other one, instead of turning it into a new tab, so splitting and unsplitting no longer piles up tabs. Ctrl+Shift+T brings the closed side back as a tab. (#796)
- Quick Look plays wide, high-resolution videos (such as a 3840x1608 movie) filling the window instead of small in the middle with black all around
- Dragging an edge of the window always resizes it; a press on the edge no longer goes to what is under the pointer (#658)
- In a WSL folder, deleting (including Shift+Delete), moving, renaming or creating items in Arke now shows in the list right away instead of after a manual refresh. (#804)

## 0.11.1 (2026-12-03)

### 修正

- With "Open folders in Arke" on, a bare server such as `\\192.168.1.5` typed in Win+R opens in Arke and lists its shares, instead of opening File Explorer (#676)
- In the Icons view, item check boxes are drawn over thumbnails instead of being hidden under them (#746)
- In the columns view, items in the parent column can be dragged like any other item, and the column scrolls when a drag nears its top or bottom (#525)
- Confirmation dialogs now work like File Explorer's from the keyboard: they open on the confirm button, Left, Right and Tab move between the buttons with a visible focus ring, and Space or Enter press the button the keyboard is on, so moving to Cancel and pressing Space no longer deletes (#564)
- Dragging files with no key held moves them on the same drive and copies them to another, as in File Explorer; a setting can make it always copy
- Drive usage bars on Home and in the sidebar are in the accent color again, so a new accent shows on Home right away; a nearly full drive still turns red (#716)
- The menu after a right-drag lists what other programs add for the target folder, such as 7-Zip's "Extract here" (#719)
- Files dropped on a program (.exe, .bat or .cmd, or a shortcut) open with it, as they do in File Explorer (#458)
- Continuing as administrator no longer asks about the same taken names a second time: what you chose before, such as Replace, is kept as long as the files are unchanged (#586)
- Items refused for lack of permission (in Program Files, say) are now asked about on the operation's own card: Continue asks for administrator permission and finishes them, Skip leaves them as they are. A rename or a new folder asks in a dialog instead. Saying no at the system's prompt changes nothing, and Arke asks again (#586)
- Folders dragged into Favorites from another program are checked as they are dropped, so a temporary folder, such as one dragged out of 7-Zip, is no longer pinned
- A favorite dragged out of the sidebar and let go on a folder stays in Favorites instead of being removed
- Going Back or Up keeps the folder you came from selected and in view when folder sizes are on and the list is sorted by size (#161)
- A folder pasted onto a link to a folder of the same name (a junction or symlink) merges into it, and only the files of the same name inside are asked about, instead of offering only Keep both or Skip (#713)
- A tab now follows its folder when the folder, or one above it, is renamed in Properties or in File Explorer, instead of staying on the old path with "path not found" (#690)
- A file on a share whose path is longer than 260 characters opens as itself, and "Open with" shows its real extension, as in File Explorer (#712)
- With monitors at different display scales, Properties opens on the monitor of the window it was opened from, at its usual size, and a window restored on another monitor keeps its saved size (#466)
- "More options" opens faster and no longer fails when you right-click again while it is still loading: a new menu doesn't wait behind one already closed, the standby menu process is warmed up with the kinds of items you right-click, and submenus that take a while to fill, such as "Open with", fill right after the rest instead of holding it up (#726)
- Network shortcuts from File Explorer show in the sidebar, and a folder shortcut opens at its target instead of a folder holding target.lnk (#744)
- Word, Excel and PowerPoint documents show a thumbnail in the icons views when Windows has one for them (the picture the document carries, or one drawn by the installed office suite), as in File Explorer
- Opening several selected files (Open in the menu, or Enter) hands them to their program in one go, as File Explorer does, so three videos open as one playlist in one player window instead of three windows (#747)
- Opening a folder or file right after renaming it, such as pressing Enter just after naming a new folder, opens it under its new name instead of sometimes failing with "path not found"
- The Properties window follows the interface scale
- "Reopen closed tab" is always in a tab's menu, gray when no tab was closed, and is in the window menu of the title bar's empty space too (#668)
- Right-dragging files from another program, such as File Explorer, into Arke shows the menu to choose copy, move or create shortcut when you let go (#667)
- The "Search this PC" key with no window open puts the cursor in the search box even when new windows open to Home, instead of Home opening over the search (#708)
- Switching between versions, such as the release and a release candidate, no longer resets your settings, and settings this version doesn't know are kept
- Program, shortcut and icon file icons are sharp in the icons view, also on scaled displays (#748)
- Searching the keyboard shortcuts finds a command by any of its keys, such as Next tab by Ctrl+PageDown, not only by the first
- "Show in folder" from another program now brings a minimized Arke window to the front when the folder is already open (#669)
- Home at the top of the sidebar and Settings at the bottom line up with the section headings and tabs, instead of sitting 4 pixels further left (#686)
- `.ts` video recordings (MPEG transport streams) are treated as videos: a frame as their thumbnail, in the preview pane and in Properties, and they play in Quick Look. TypeScript files with the same extension still show as code
- The automatic update setting now says Arke checks about once an hour, as it does, not once a day
- Screen readers read the update state in Settings › About, such as "Arke is up to date": with the Updates card's name, when it changes, and Tab now stops on it (#322)
- Deleting a saved workspace can be undone from the notice that appears
- Arke no longer runs wsl.exe to list WSL distros in the sidebar; it reads them from the registry, which some antivirus programs flagged and which could take seconds (#734)

## 0.11.0 (2026-12-01)

### 新機能

- Acrylic is a new background material on Windows 11: the sidebar and top bar show the desktop and the windows behind, blurred. Pick it in Settings › Appearance › Background material
- Music files show the cover art they contain as their thumbnail and in the preview; songs without cover art keep their icon (#449)
- While recording a shortcut in Settings, Backspace now clears it, so a command can be left without a key; Reset brings the default back (#604)
- Copying or moving onto names that are already taken now asks in Arke's own dialog instead of Windows': every item is listed with both sizes and dates (the newer one marked), each with its own Keep both, Replace or Skip, plus buttons for all. Folders with the same name are merged and the files inside them are asked about too; nothing that appears meanwhile is ever replaced
- When copying, moving, deleting, renaming or making a folder needs administrator permission (in Program Files or at the root of C:, say), the notice and the operation center offer "Continue as administrator": Windows asks for the permission and Arke does the rest, with its own progress and Cancel, asking first about any names already taken (#586, #575)
- Ctrl+middle click opens a folder in a new tab and switches to it (#591)
- Folders given a custom icon in File Explorer (through their desktop.ini) show it in Arke too, sharp at every size: in large icons a 256 px icon fills the tile like a cover. The favorite tiles in the sidebar show it as well (#274)
- Settings › Search sets where Ctrl+F searches: this folder, its subfolders or this PC (#513)
- Photoshop (PSD, PSB) and Illustrator (AI) files show the thumbnail saved inside them, in the icons view and the preview, without any thumbnail add-on installed; a file saved without one keeps its icon (#365)
- Properties of a whole drive counts its space right away from the search index when Search this PC follows the drive with the search service: the build folders the index skips are counted while it is built, so they are no longer walked, and one that changed since is walked only once
- A key that brings Arke forward from any program with the cursor in "Search this PC": set it in Settings › Keyboard shortcuts, none is set by default (#293)
- The preview lists a video's resolution, length and bit rate, and a music file's length and bit rate, as File Explorer's details do; Quick Look shows the resolution and length beside the size (#574)
- The buttons beside the path bar now depend only on the window's width, not on how deep the folder is: the path bar keeps its share of the row, and a path too long for it collapses into "…" (click the bar's empty end to see all of it) (#528)
- Chinese names can be found by their pinyin, in full or by initials: typing baogao or bg finds 报告.docx and 報告.docx, in Simplified and Traditional, when filtering a folder, searching subfolders and searching this PC (#217)
- Portable mode: put a file named `portable` or a `data` folder next to arke.exe and Arke keeps its settings, index, log and thumbnails there, and writes nothing else to Windows (#345)
- The Recycle Bin has a search box in its title bar: Ctrl+F filters the bin by name or by the folder an item was deleted from (#559)
- Arabic, Hebrew, Persian and other right-to-left text shows in the right order in file names, the path bar, previews and everywhere else, instead of reversed; long names wrap onto two lines in the icons view in reading order, and a shortened name ends with its ellipsis on the left, where it stops reading (#277)
- Dragging the search box moves the window, like the rest of the title bar
- The search box now shows the filters you set (type, size, date) as tokens before your text, with the scope on its right, so the blue chip in the folder's toolbar is gone; Backspace at the start of the box removes the last token, and a narrow box shows them as a count
- The item count and what's selected (how many, and their size) now show in a thin status bar under the list, leaving the row above it more room for the path; Settings › Files and folders can hide it (#528)
- With Search this PC turned on, searching the subfolders of a folder on a local drive, file contents included, takes the results from its index instead of going through every folder, so a large folder is searched much sooner and online-only cloud files are still never downloaded; folders the index skips are still searched, and results of Search this PC show the same attributes as the folder listing (#563)
- Quick Look plays videos: they start playing with sound, with play and pause (K), seeking (← and → by 5 seconds, or the bar), volume, and full screen (F or a double-click; Esc leaves it). The controls lie over the picture and step aside while it plays. Videos are decoded on the graphics card in a separate process, so a codec that crashes or hangs never takes Arke down; a video that can't be played there shows its first frame and Open, as before (#37)
- Video thumbnails in the icons view wear a small play mark, so videos are easy to tell from photos (#481)

### 修正

- Screen readers: Home's drives, folders and recent items are now read as buttons, not links (#322)
  Dropdowns change their value with Up, Down, Home and End while closed, like a Windows combo box; Alt+Down or F4 opens the list (#322)
  Tab goes through the search panel and the pane row's buttons in one step each; the arrow keys move inside them (#322)
- Dragging files out of Bandizip with its fast drag and drop on extracts them into the folder they are dropped on, as in File Explorer (#553)
- Opening a drive with a blank disc now says the disc is blank and offers to burn it with File Explorer, instead of waiting many seconds to list nothing (#470)
- Searching this PC for a single letter is faster again: a query that nearly every name matches no longer takes a detour through the distinct names first
- Cloud folders whose sync program only adds online-only files once a window shows the folder fill more reliably when you open them, and pressing F5 in one asks the sync program for its files again (#319)
- The Preview button now also turns the column view's preview column on and off; off leaves just the parent and current folder columns (#649)
- In the permanent delete dialog, Y confirms and N cancels, like in File Explorer (#603)
- Settings › Context menu names each entry as the menu itself does, in every language (#655)
- Copying or moving to a drive that can't keep some of a file's properties (an exFAT USB drive) no longer fails: Arke asks, as File Explorer does, whether to copy those items without them or skip them (#613)
- Ctrl+D moves the selected items to the Recycle Bin, as in File Explorer
- When deleting fails on many items, the message now says how many failed, the most common reason and the names you know, instead of a long run of hashed file names (#575)
- The dialog's confirm button looks pressed while Space is held down on it (#564)
- A CD or DVD drive, or a mounted disc image, no longer offers Format and Disk Cleanup in its menu, as in File Explorer
- Files held over the path bar, Back or a sidebar folder until it opens can be dropped on the blank area of the folder it opened; the drop used to do nothing (#596)
- Eject on a CD, DVD or virtual optical drive now ejects the disc or image, as in File Explorer, instead of failing with "is using it" (#637, #643)
- Files dragged in from the desktop or another program now follow the keys held, as in File Explorer: Shift moves, Ctrl copies, Ctrl+Shift creates shortcuts, and the cursor shows which (#609, #639)
- When an operation fails on many items, the error message and the operation center can show the full list of failed items with the reason for each (#575)
- The fast Recycle Bin no longer turns itself off until Arke restarts when the first delete goes into an empty bin: that delete goes through Windows, and the next one is fast again
- The sidebar's Favorites heading now sits above the favorite tiles, so they no longer look like part of Home, and collapsing Favorites folds the tiles away too (#648)
- Opening a folder with forward slashes, such as `arke /e/notes` from Git Bash, now opens that folder in Arke instead of File Explorer's default location (#550)
- The Shelf can be hidden from the sidebar like the other sections: right-click its row › Hide, and right-click the sidebar's empty space to show it again. What it holds stays
- Home no longer shows its "Network locations" block when the Network section is hidden in the sidebar (#584)
- Home has the path bar too: press Ctrl+L or click it, type or paste a path and press Enter to go there in the same tab; Esc goes back to Home (#479)
- Clicking Home in the sidebar while a Home tab is shown no longer closes that tab, so "+" keeps adding tabs at the end (#581)
- Home has a search box too: Ctrl+F there searches this PC in the same tab, instead of jumping to the folder under Home (#559)
- The drive usage bars on Home are gray like the sidebar's, and turn red only when a drive is nearly full
- In languages with long labels such as Spanish, the Information panel's labels no longer run over their values (#597)
- The taskbar jump list's category for favorites is now named Favorites, so it no longer shares the name with Windows' own Pinned category (#551)
- Pasting thousands of files where many of the names are taken asks once and runs to the end; a question from a copy in a tab in the background brings that tab forward instead of waiting unseen (#642)
- New windows after the first now open at the remembered window size, centered, instead of the default size (#583)
- Settings › About › Licenses also lists the third-party material that isn't code, such as the Unicode CLDR data pinyin search reads
- Long paths: a name of up to 255 characters can be typed or pasted (a longer paste is cut to fit, as in File Explorer), and items past 260 characters, on a drive or a network share, are renamed, put back by Undo, copied and opened with their real names and extensions, and a folder that deep updates by itself when its contents change (#645)
- Right-clicking at the edge of an open menu no longer closes it (#600)
- A context menu that opens with the pointer over "More options" no longer opens it by itself; it opens once the pointer moves (#601)
- Middle-clicking Settings, the Recycle Bin or Home opens it in a new tab behind the current one (#599)
- A new tab no longer flashes an empty sidebar and Home page for a moment as it opens (#588)
- New tabs open where a browser puts them: a new tab, Ctrl+T and tabs from the sidebar go to the end, and folders opened in new tabs from a tab's content go right after it, in the order you opened them (#656)
- The drag card no longer stays on screen after a folder is dropped where nothing happens, such as onto itself (#578)
- A OneDrive folder now shows the sync arrows while a file inside it is still uploading, instead of a green check (#619)
- Drive cards show the free space and usage bar of a disc in an optical drive, and an empty drive still lists at once (#647)
- "Open in Terminal" and "Duplicate tab" are in the command palette, so Settings › Keyboard shortcuts can give them a key (#632)
- A long folder list under a path bar arrow now has a scrollbar (#558)
- The path bar is always drawn as a field, like the search box, so it stands apart from the buttons beside it (#646)
- Ctrl+W closes the Properties window, like Esc (#566)
- The permanent-delete dialog opened during a rename takes Space and Enter itself, instead of Space opening Quick Look (#565)
- In the permanent-delete dialog, Space now confirms when it is released, like a button in Windows (#564)
- A large Recycle Bin no longer stays on "Loading": the first items show at once and the rest follow as they are read (#660)
- Refreshing (F5 or the refresh button) now shows it happened: the list fades back in once the folder has been read again, like File Explorer's brief flash; with animations off, the refresh button lights up for a moment instead (#612)
- Ctrl+Shift+T brings back a closed Home, Settings or Recycle Bin tab as that page, and a middle click on Home opens it in a new tab as it does for Settings (#599, #657, #660)
- Running in the tray after the last window closes, Arke gives back the graphics memory and the idle thumbnail threads that window left behind, so it uses less memory while no window is open (#658)
- The Settings and Recycle Bin tabs come back, in their place, when the last tabs are restored (#598)
- In search results, the Location column can be resized by dragging its edge, a long location keeps the start and the end of its path, and a narrow Modified column cuts the date instead of drawing over the next column (#624, #625, #626)
- While search results show in a tab, the tab, the window title and the address bar now say "Search results in …" instead of still naming the folder (#562)
- In the dual-pane view, the divider can be dragged from its right side too, instead of starting a selection box in the right pane (#567)
- In split view, the Type column now shows in panes wide enough for it instead of always being left out
- Folders opened from the Start menu (Documents, Downloads and the like) now bring Arke to the front instead of only flashing its taskbar button (#573)
- Tabs on the top strip show the folder's full path when you hover them, like tabs in the sidebar (#577)
- Arke pinned to the taskbar from one of its windows opens a window when clicked; while Arke stayed running in the background, the pin started it in the background and nothing appeared. Pins made before, such a pin included, are updated once and keep sharing the button of Arke's windows (#589)
- Thumbnails seen before come back faster: the disk cache keeps them in a few large files instead of tens of thousands of small ones, which antivirus no longer checks one by one. The old cache folder is deleted once, so thumbnails are made again as folders are opened
- On a touch screen, dragging a finger now scrolls the file list and glides on after a flick instead of drawing a selection box; to move files, press and hold before dragging, as in File Explorer (#378)
- Typing in the file list now also jumps to Chinese names by their pinyin: `wd` or `wendang` selects 文档 (#659)
- Buttons, key labels and text boxes look and respond the same everywhere: one set of button styles with a pressed state and the keyboard ring, keys shown as key labels in View options, the palette and Quick Look, and one look for text boxes
- Tidier controls: the shelf's Copy here, Move here and Clear are proper buttons with icons, shortcut keys show as plain key labels, the context menu's rows reorder as smoothly as the favorites, the download route field shows its whole hint, and selected segments sit rounded in their track
- Smoother, more even sidebar: tabs and Home's favorite cards drag like the favorite tiles (the dragged one leaves its place empty and glides into its new place when let go), the highlight of the current folder and of the active tab moves to the new one instead of jumping, the Home row lines up with the tabs and the path bar beside it, and Background tint can make the sidebar and top bar the same color as the file list, white or dark (#576, #574)
- Without the search service, files added while Arke was running are still found by Search this PC after Arke restarts, instead of only once the index is rebuilt
- Win+E on a minimized Arke now reliably brings the window to the front instead of sometimes leaving it behind the other program (#573)
- Windows opened on a second monitor with another display scale, like Properties, keep the size they were given instead of being scaled twice (#466)
- Files in WSL can be copied to a Windows drive, names ending in a dot or space included; Linux links and other special files, which Windows can't read, are listed as failed instead of holding up the copy (#594)
- Files copied inside a zip folder in File Explorer now paste into Arke

## 0.10.3 (2026-11-29)

### 修正

- A favorite let go over the tab strip goes back instead of being removed (#548)
- Files dragged from File Explorer onto the edge of a favorite now move into it instead of doing nothing (#556)
- Turning on "Open folders in Arke" no longer briefly writes a registry entry that some antivirus programs flag as an attack (#540)
- Markdown previews no longer show HTML tags as text: images show their description, wrapper tags are hidden, and long text in a centered table column wraps instead of running into the next column (#547)
- Properties starts counting a folder or drive as soon as it has read the item, instead of waiting for the picture and program name, so the size shows up sooner and the window stays responsive
- Properties for a drive now counts the folders the search index skips (build folders) in parallel and shows the totals growing instead of appearing stuck
- Screen readers can use more of Arke: each version on the What's new page says whether it is expanded and its notes can be read, the setup guide takes the focus when it opens (Tab stays in it, Esc closes it and the focus goes back), and the Sort and View options menus open from the keyboard on the checked option, with the arrow keys to move, Enter or Space to pick and Esc to close (#322)
- A submenu in the context menu now closes when the pointer rests on the icon buttons below the rows (#549)

## 0.10.2 (2026-11-28)

### 修正

- In column view, the first column at a drive's root now lists the computer's drives instead of staying empty (#523)
- In column view, the parent column now updates when files are copied or moved into it or change elsewhere, and F5 refreshes it (#524, #430)
- The shortcut list now calls Ctrl+Shift+F "Search subfolders", so it can be found by what it does (#514)
- Signing in to a WebDAV or SFTP address typed without a user name now opens the folder instead of asking to sign in again
- The sidebar edge and the other dividers light up when the pointer is anywhere over them, and stop dragging when the button is released anywhere
- Home no longer shows the Favorites cards when the Favorites section is hidden in the sidebar (#539)
- Opening a new Home tab no longer turns the current Home tab into the user folder; several tabs can show Home at the same time (#530)
- The icon buttons at the bottom of the right-click menu no longer show a letter like "(N)" after their names in Chinese and Japanese; while access keys are shown, the letter appears small beside the button's icon (#422)
- Folders on some network drives (NAS) no longer reload over and over, which made the address bar flicker (#536)
- Files opened from Arke now show up in Windows' recent items and in the opening app's taskbar jump list, as with File Explorer (#532)
- The pane row's view tools give way to the path bar too: when the row gets narrow, the view switcher shrinks to the view options button, then Sort moves into "⋯" (with the current column and direction checked), the item count is left out, and in split view synchronized browsing and compare move into "⋯" (checked while on), all before the selection's buttons and long before the path bar loses a level (#474, #528)
- The drive no longer flickers in the path bar while its levels fold into "…" as the pane narrows (#538)
- Copying or cutting files from a phone or another remote location no longer downloads everything first: pasting streams them with progress and no size limit, also into File Explorer. Leftover temporary copies are cleaned up (#529)
- When the pane row gets narrow, the selection's summary shortens first, then its buttons move into "⋯" one at a time, the least used first, instead of all at once; the path bar keeps its levels until only "⋯" is left (#528, #388)
- With many tabs on top, tabs no longer shrink until their titles are cut to a letter or two: past a readable width the tabs scroll, with arrow buttons at both ends of the strip, and inactive tabs no longer keep empty room for a hidden close button (#533, #541)
- Automatic updates now look for a new version about once an hour instead of once a day, so a release that follows another on the same day shows up within the hour

## 0.10.1 (2026-11-27)

### 修正

- With single-click opening, Alt+click (or Alt+double-click) opens the item's Properties, as in File Explorer (#493)
- Back and Forward now go through Home and the Recycle Bin too, like any folder (#490)
- A cloud folder (such as WPS Cloud) that its sync program fills a few seconds after you open it now shows the files as they arrive, instead of staying empty until you leave and come back (#319)
- While the name-conflict question is open, the notification no longer says the move or copy is done, and the final count reflects your choices
- The favorites tiles now belong to Favorites: hiding Home no longer hides them, and hiding Favorites hides the tiles together with the list. If you hid Home only to get rid of the tiles, hide Favorites instead (#463)
- "Folders: Before files" again puts folders after the files when sorting in descending order, like File Explorer. A new "Always first" keeps them on top in both directions; if you preferred 0.10's behavior, pick it in Settings (#499, #435, #386)
- Menus taller than the screen now fit on it and scroll, so every item can be reached; the Cut, Copy, Rename and Delete buttons stay in view, and Home and End jump to the first and last item
- The mouse back and forward buttons now act when released, like File Explorer and browsers, instead of when pressed (#497)
- The Properties window opens on the same monitor as the window it was opened from (#466)
- Holding Shift while clicking Delete deletes permanently after asking, and Space confirms the "Delete permanently?" dialog, both as in File Explorer (#517, #422)

## 0.10.0 (2026-11-27)

### 新機能

- Compressing several items names the archive after their folder, and the new archive is selected and ready to rename (#409)
- Copies and moves, and Space, can go to any program you name in Settings (an external copy program and a preview program, each a command line with placeholders such as `{sources}`, `{dest}` and `{file}`). They replace the TeraCopy and QuickLook switches, which are converted automatically. "Open with" no longer lists VS Code, Zed and Cursor on its own; add any program there yourself
- Selecting several archives and choosing Extract extracts each into its own folder, and an extraction or compression started while another runs waits its turn in the operation center (where it can be cancelled) instead of being refused; zips with many files extract faster on SSDs (#407)
- The right-click menu has access keys: press an item's underlined letter to pick it, and items that share a letter take turns (#422)
- Double-clicking a search result's Location opens its folder with the item selected; double-clicking elsewhere on the row still opens the item (#398)
- Search results can be multi-selected like a folder's items, with Ctrl+A, Ctrl or Shift+click, Shift+arrow keys or by dragging a box, and copy, cut, delete, dragging, the context menu and "Add to shelf" take every selected result, even from different folders (#413)
- Right-clicking a sidebar section's heading opens the menu that chooses which sections are shown, so a hidden section can be brought back even when the sidebar has no empty space (#465)
- Settings has a search box: type to find a setting on any page, in your language or in English, and pick it to go there (Ctrl+F) (#400)
- A setup guide on first run: pick the file manager you're coming from (File Explorer, Total/Double Commander, Directory Opus/XYplorer or Finder) to set Arke up the same way, choose the look, decide whether Arke opens your folders, and bring in your Quick access pins. It opens again from Settings › About and the command palette
- New installs no longer expand the sidebar tree to follow the current folder; right-clicking the sidebar's empty space has "Expand to open folder" to turn it on or off (#416)
- The sidebar's places list has the same scrollbar as the tab list when it doesn't fit, so it can be dragged or clicked to scroll precisely (#427)
- Tab and Shift+Tab walk through the file lists, sidebar, path bar, toolbar buttons and search box, so the other pane of a split view is one Tab away (#322)

### 修正

- Arke started as administrator by another program now reopens as the user instead of staying elevated
- The Back and Forward buttons now name the folder they go to, and the tabs in the sidebar show their folder's full path when you hover them
- Chinese, Japanese and Korean characters take the shapes of the interface language: Windows picks the fallback font for it, instead of a fixed list
- Cloud folders such as WPS Cloud show their online-only files as soon as you open them, and files that are synced no longer show a red "not synced" mark (#319)
- In column view, dragging items onto a folder or the empty space of the parent column now moves or copies them there, and holding a drag over the path bar's "…" lists its levels as drop targets (#430)
- Compact list density is now as tight as File Explorer's compact view, and the sidebar's folders, places and tabs follow the density too (#438)
- Searching inside files (`content:`) is faster
- Ctrl+F in the search box goes back to searching this folder after Ctrl+K or Ctrl+Shift+F (#388)
- Ctrl+Shift+V now pastes in the address bar, search box, rename box and other text boxes, like Ctrl+V (#428)
- In Details view, the header and the rows now stay aligned when scrolling sideways, also after scrolling past the end or when the columns fit again, and scrollbars stay fully drawn when Windows' "Always show scrollbars" is on (always on Windows 10) (#454)
- Clicking quickly several times no longer opens something with every click after a double-click (#425)
- Dragging a file now starts after the same distance as in File Explorer (your system's drag setting, usually 4 px), so a slightly shaky click no longer moves it by accident
- The external preview program can also be reached through a named pipe, so a program that's already running opens previews instantly; a command line after `||` starts it when it isn't running. QuickLook settings from 0.9 are converted to this
- F6 into the sidebar lands on the current folder's row, or the nearest folder above it, without opening the tree (#416)
- With folders before files, folders now stay on top in descending order too (#435, #386)
- Home cards open on a double click, or on a single click with "Single click to open" on, like the recent files (#426)
- Home works from the keyboard: Tab shows a focus ring on a card, the arrow keys move between the cards, Enter opens one and Shift+F10 opens its menu, and screen readers read the card under the ring (#322)
- Tab no longer gets stuck on the Home page: it walks through the sections of the page, then moves on to the other parts of the window, and Tab in the Recycle Bin page moves on too (#322)
- The whole-PC search index is rebuilt once after updating (results say they may be incomplete until it's done); it now takes about a fifth less memory, and the first search after starting Arke waits less on the disk
- In the light theme, menus, tooltips, dialogs, flyouts and notes lose their drawn outline: a soft shadow right at the edge sets them apart instead, so they look lifted rather than outlined (#403)
- The file list starts a little further from the sidebar and a row's highlight keeps a small gap to the next one, as in File Explorer, so a box selection started beside the sidebar no longer grabs a file (#448)
- In the right-click menu, Open in Terminal is picked with T, as in File Explorer, and Shift with Delete's letter deletes permanently after asking, like Shift+Delete (#422)
- Context menu entries from extensions that only appear for File Explorer's menu flags, such as FastCopy's, now show up (#439)
- New tab is now a "+" in the sidebar's Tabs heading, leaving its row to the tabs (#301)
- The operation center is tidier: its header lines up with the list and always offers Pause queue and Clear finished, a line separates each operation, icons and buttons sit on the middle of their operation, and a long file name is shortened instead of the item count; the progress note at the bottom keeps its text on one line; dialogs, flyouts, notes and drag previews get a softer, more natural shadow (#403)
- Arke no longer closes right after starting on Windows installs where some system components were removed (such as the cloud files API); those features are just turned off (#462)
- Images open in Windows Photo Viewer again instead of staying on Loading (#412)
- The preview and the details follow a file you save again, whether the program writes it in place or replaces it (#434)
- The preview pane and Quick Look show large text and log files faster: only the lines on screen are laid out, and scrolling past the first 64 KB goes on through the rest of the file
- Deleting many files permanently (Shift+Delete, emptying the Recycle Bin) is faster
- USB drives, SD cards and RAM disks now get thumbnails and folder sizes like internal drives
- The search box's hint now always starts with "Search", whichever scope is chosen: the folder, its subfolders or this PC (#388)
- With items selected, the pane row folds its buttons into "⋯" before they squeeze the path bar, so the parent folders stay in reach (#388)
- File icons from Windows are drawn at the size shown, so thin lines are no longer cut off at the left edge (#455)
- Following the current folder in the sidebar only opens This PC's tree: a favorite's row stays as you left it, a favorite that is the current folder is the selected row, and a favorite and the same folder under This PC open and close on their own; the sidebar scrolls to the folder's row there even inside a favorite (#424)
- The line between the sidebar's places and tabs now moves up under the places when they get shorter (a collapsed section, a hidden Network), instead of leaving an empty gap (#453)
- In "Open items with a single click" mode, each click now opens, so quick clicks go down several folder levels, as in File Explorer (#425)
- Settings › About has a "Star Arke on GitHub" button and What's new ends with a short line about it; both only open Arke's GitHub page. What's new can also be used from the keyboard: Tab and Shift+Tab move through the versions and links, Space and Enter press them
- Network folders (`\\server\share`, mapped drives) opened from other programs now go straight to Arke without File Explorer's window showing first; one Arke can't open goes back to File Explorer (#285)
- The content area sits closer to the window's edges, as the page does in Edge, with smaller corners; Compact list density brings it closer still and Comfortable keeps the old spacing (#429)
- The Type column uses the names Windows has for file types, so it reads and sorts like File Explorer and shows names you customised
- Dragging a link from a browser's address bar, or other virtual files, into a folder on another drive creates the file instead of failing with a thread mode error (#461)
- A USB drive or external disk is listed once under This PC, no longer again as a portable device (#437)
- A file dragged out of a zip folder or another program no longer shows its size as a number of items while it gets ready, and finishes as one item instead of two (#456)
- Copying or pasting large files from remote control programs such as NetEase UU Remote no longer stays stuck while getting the items ready, and Cancel now stops such a copy right away (#456)
- On Windows 10 the window has its top border again (#420)

## 0.9.2 (2026-11-25)

### 修正

- Cloud drive folders whose sync app only adds online-only files once a folder is opened in File Explorer (like WPS Cloud) now show those files in Arke too, without opening the folder in File Explorer first (#319)
- With "Open folders in Arke" on, folders opened from other programs reach the running Arke directly instead of starting it again, so "Open file location" also works in programs that block starting other programs, like WPS Office (#340)
- The Network section of the sidebar can be hidden, like Favorites and This PC: right-click its heading, and right-click the empty space of the sidebar to show it again. Mapped network drives then show under This PC, as in File Explorer (#387)
- The progress note at the bottom shows scissors while moving files, as the operation center does, instead of the copy icon (#403)
- Folders reached through a junction, such as Scoop's `current`, open in an Arke the installer started after installing or updating, and in the terminals it opens, instead of failing with error 448. Files whose app was installed with Scoop open in that app instead of asking which app to use (#406, #392)
- Searching subfolders or This PC lists only the names that contain the text as typed; names that merely share some letters wait under a closed "Similar results" row, and show right away when nothing matches exactly. Start with `'` for exact matches only (#396)
- The line between the places and the tabs in the sidebar always shows, so it can be found and dragged; clicking it without dragging no longer fixes the places' height
- With "Open folders in Arke" on, a folder another program opens with `explorer.exe <folder>` (or `/select,` a file, or the Recycle Bin) opens in Arke without File Explorer's window showing first (#285)
- Selecting text by dragging in a text field keeps extending the selection when the pointer leaves the field (#410)

## 0.9.1 (2026-11-25)

### 修正

- In the dark theme, the dark icons Windows gives its menu items under "Show more options" (like Share) are drawn in the text color, so they can be seen (#394)
- A link whose target has characters that aren't valid Unicode shows that target and goes to it, instead of a garbled path that doesn't exist
- Arke starts when it's asked to open a folder whose name Windows allows but isn't valid Unicode, instead of closing at once
- When a drive is removed under a tab showing the Recycle Bin, nothing of that drive follows the tab to your user folder any more
- Deleting to a Recycle Bin with many items in it no longer takes tens of seconds, and when the bin is full the oldest items make room, as in File Explorer (#379)
- Screen readers such as NVDA can read Arke: the file list, sidebar, address bar, Settings and the context menu are announced as the focus moves, instead of nothing at all (#322)
- Clicking inside the search box while you're typing in it puts the caret there, instead of selecting all the text (#390)
- Settings can be used from the keyboard: Tab and Shift+Tab move through the controls with a ring showing where you are, Space and Enter press them, the arrows pick a theme, accent or tint tile and move the opacity slider, Up and Down change the category, and F6 goes between the categories and the page (#322)
- Settings, saved workspaces, the shelf, folder views and search history are written to the disk before they replace the old file, so a power cut right after a change can no longer leave them empty
- A screen reader reads each folder in the sidebar tree at its real depth instead of "level 1", and no longer says "not selected" on every other row (#322)
- Launchers and scripts can ask Arke's `state` without the selected items (`"selection": false`), so tools that only need the open folders stay quick when thousands of files are selected
- Long error messages are no longer cut off: when the text doesn't fit beside its buttons, the buttons move below it and the message uses the full width of the notification
- The toolbar buttons can be used from the keyboard: F6 now stops at the toolbar after the path bar, Left and Right move between its buttons with a ring showing where you are, Space and Enter press them, and Esc goes back to the file list; screen readers announce the button you are on (#322)

## 0.9.0 (2026-11-24)

### 新機能

- Ctrl+N opens a new window on the current folder (#314)
- Sorting works like File Explorer: with folders first, a descending sort (by name, date, size and so on) puts the folders after the files, so the newest files come first when sorting by date; by type folders stay first (#177)
- The Downloads folder opens by Date modified, newest first, like File Explorer, until you pick another sort there (#248)
- Grouped by a date, folders go into the section of their date like files, after the files when newest first and before them when oldest first, as in File Explorer (#286)
- Pinned tabs come back the next time Arke starts, whatever "New windows open to" is set to (#298)
- While renaming, Tab saves the name and starts renaming the next item, and Shift+Tab the previous one (#310)
- Screen readers and the keyboard can reach the sidebar: F6 (Shift+F6 back) moves between the file list, the sidebar, the path bar and the search box; in the sidebar the arrow keys move between rows, Right and Left expand and collapse, Enter opens. Screen readers can open and expand sidebar rows even when they are scrolled out of sight (#322)
- Zip and 7z files made by 7-Zip, WinRAR, Bandizip and others extract even when they use a compression method other than the usual one: Deflate64, BZip2, LZMA, XZ, zstd and PPMd in zip, BZip2 and Deflate in 7z. One compressed in a way Arke still can't read offers to open it with your default app (#341)
- Extracting a password-protected zip or 7z asks for the password, and asks again if it's wrong; ZipCrypto and AES are supported (#346)
- `arke.exe --search <text>` opens a window that searches the whole computer for the text (#188)
- Copying many small files between local SSDs is much faster: Arke copies several at once instead of handing each one to Windows. Fast copy in the settings turns it off
- Groups can be collapsed and expanded with the chevron on their header (or a double click); the keyboard, Select all and Shift ranges skip collapsed items (#287)
- Home, Favorites and This PC can be hidden from the sidebar: right-click the title › Hide, and right-click an empty spot in the sidebar to bring them back; the tabs get the room, in the collapsed sidebar too (#323)
- Folders named by their desktop.ini, such as Desktop, Documents and Downloads in your user folder on a non-English Windows, show that name as in File Explorer, also when an older program wrote the desktop.ini in your language's legacy encoding: the list sorts, filters and jumps by it, and renaming one changes that name while the folder keeps its own (#370)
- The context menu is shorter: New folder and New file are in a New submenu, a folder's menu has a New folder button beside Cut and Copy, and Move to new folder can be turned off in Settings › Context menu (#190)
- The context menu's entries can be reordered by dragging them in Settings › Context menu, the pinned Windows commands too, with the preview following as you drag; Reset puts back the order along with the entries turned off (#263)
- A whole submenu under More options, such as Send to or an app's own submenu, can be pinned to the main menu with its pin button, and shows there as a submenu (#88)
- A › before the drive in the path bar lists Home, Documents, every drive with its free space and the network shares you opened, so you can jump to another drive from the path bar (#354)
- Right-clicking a folder in the path bar shows the same menu as in the sidebar; on a drive it has the drive's rows and Properties (#257)
- Phones and other devices connected by USB show under This PC: browse them, copy files to the PC and open them. Arke only reads from them for now, so nothing on the phone changes (#292)
- Screen readers can use more of Arke: menus, dropdowns and expandable cards open with Enter (sort, view options, the path bar's folder lists, every setting with a list, "More options"), the Menu key opens the context menu, settings read their descriptions and have headings, the context menu settings and shortcut keys are named, and Properties reads its details (#322)
- Search results in subfolders and across this PC can be sorted by clicking the Name, Location, Modified or Size header; a third click goes back to relevance (#55, #217)
- A Sort button beside the view switcher, and Sort by in the empty-space right-click menu, sort the list by name, date, type, size and more, ascending or descending, in every view (#179)
- The vertical tabs get a scrollbar when they don't fit, and the active tab is scrolled into view (#323)
- Updates are signed: Arke installs only downloads, and shows only update notes, signed with its own key. Where GitHub is slow or blocked, Settings › About › Updates › Download route sends update checks and downloads through a mirror or HTTP proxy you choose, and says when it had to use GitHub directly (#249)
- The tabs show the name of the saved workspace the window was opened from or last saved as, next to the Tabs heading or, with tabs on top, before the Workspaces button (#269)

### 修正

- With "Open items with a single click" on, a new switch under it turns off selecting the item the pointer rests on, as File Explorer on Windows 11 does; a finger or pen no longer selects by hovering (#46)
- Alt+double-click on an item opens its Properties, as in File Explorer (#337)
- `--api run` brings Arke to the front for commands that move focus, such as the search boxes and the command palette
- While a confirmation dialog is open, nothing behind it can be clicked, hovered or scrolled anymore, and it covers the whole window (#368)
- The favorite tiles in the sidebar go four, three or two a row by the sidebar's width, so each has room for a readable name, instead of four a row once there are more than six (#371)
- Recent files on Home now follow "Single click to open": one click selects, a double click opens (#308)
- The first time "More options" opens, a line at its end says that the pin next to a command keeps it in the main menu
- A drive or known folder in the favorites list is shown with its name and icon, as on the tiles ("Local Disk (C:)" instead of "C:\") (#371)
- A pinned "Run as administrator" no longer shows up for a moment on files it doesn't apply to, such as zip files, before going away: a pinned command is drawn as the menu opens only for the kinds of items it showed on before (#325)
- The Recycle Bin, once removed from the favorites, can be added back by right-clicking an empty spot in the sidebar (#308)
- The Recycle Bin no longer closes when the drive of the folder under it is removed; only the folder behind it moves to your user folder
- Names and the Type column sort the way File Explorer sorts them in your language, including Japanese, Chinese and other scripts, symbols and full-width characters (#331)
- The "Tab position" settings card is now called "Tabs and sidebar"

## 0.8.1 (2026-11-23)

### 修正

- "Send to" is listed by Arke from its folder: pinned Send To commands show at once and never go missing, "Show more options" opens faster and its Send to submenu is always complete; a source read only in part no longer makes a pinned command disappear (#278)
- Pinned Windows commands seen before, such as "Run as administrator", are in the context menu the moment it opens instead of a moment later, with their icons even in the first menu after Arke starts; an item's menu is read while the right button is still down (#325)
- "Show more options" no longer waits for any submenu an extension is still filling: it opens with the rest, and such submenus are filled right after; how long it took, and what was left filling, goes in the log (#278)
- Right after a command from "Show more options" runs, the next right-click no longer waits about a second for a new menu process: a spare one, kept at about 0.5 MB until needed, takes over at once (#278)
- Grouped lists no longer show section headers in the wrong places after a file is renamed, such as a download finishing (#335)
- Pressing Alt+Tab while dragging files no longer drops the drag: the files go on as a Windows drag, so they can be dropped in the window switched to, as in File Explorer (#326)
- A file renamed only in case, or reported by its short name, no longer shows twice until F5; search finds it under its new name too (#310)
- Search this PC uses less memory over a long session: temporary files made and deleted since the index was built no longer leave records behind. A new folder deleted with its contents no longer leaves those files in search results until the next index update. Tabs that never search no longer keep a search thread
- PDF previews keep at most 96 MB of rendered pages across all tabs, instead of up to 12 pages in each tab
- The preview pane no longer keeps every picture it has shown in video memory, which grew by about 7 MB per picture until Arke was restarted
- A favorite with a long name stays on its tile, its name cut off and shown whole in the tooltip, instead of being drawn in the list below, where dragging it back to the tiles did nothing and new favorites with long names always landed. The list holds what you move there (#174)
- "Pin to Start" no longer shows under "Show more options": Windows only lets File Explorer run it, so from Arke it always failed with "access denied" (#344)
- The menu on a folder's empty space has Properties, which opens Arke's window for that folder (like Alt+Enter with nothing selected) instead of File Explorer's dialog from "Show more options"
- Fonts named only in another language (some Chinese fonts) show in the font list instead of being left out (#343)
- A failed update download says why (timed out, name not resolved, can't connect) instead of showing an empty reason (#343)
- Updating or restarting the search service no longer rebuilds the whole index: once the service is back, search picks up changes from where it left off, including those made meanwhile (#343)
- The Recycle Bin page shows what was deleted from exFAT and FAT drives (most portable drives), and can delete it for good; it only listed NTFS drives' items (#330)
- A USB stick or portable drive plugged in while Arke runs shows in the sidebar right away, and leaves it when pulled out, instead of only after a restart (#330, #356, #359)
- Removing Arke installed with Scoop hands folders back to File Explorer: Scoop runs the removal from the version folder while the registration points through its `current` link, so the two were taken for different copies and folders kept opening the deleted Arke
- With UAC turned off (every program, File Explorer included, running as administrator), folders opened from other programs open in Arke again: only a File Explorer window running above Arke's level is left alone (#343)
- Removing Arke keeps its settings folder when handing folders back to File Explorer failed, even when told to delete the settings: the backup of what to put back is in it, so running the removal again can finish instead of leaving folders pointing at the removed Arke (#360)

## 0.8.0 (2026-11-22)

### 新機能

- Double-clicking a folder in the sidebar's tree expands or collapses it, as in File Explorer; the first click still opens it. (#242)
- The folder tree under This PC follows the folder you're in: it opens down to it and marks it, scrolling it into view if needed, and closes again what it opened once you go elsewhere. Folders you expanded yourself stay open. (#241)
- Favorite tiles move like app icons on a phone: a dragged tile lifts under the pointer, the others slide aside to make room, and it settles into its new place when you let go. To remove a favorite, drag it (a tile or an entry of the list) out of the sidebar and let go, like an app off the macOS Dock; a trash badge shows it will go, and the toast that follows has Undo.
- A favorite whose name doesn't fit on a tile is listed as a row under the tiles instead of being cut off. It keeps its place among your favorites, so it goes back to its tile when the name fits again (a wider sidebar or a shorter name). (#174)
- Favorites can be renamed: right-click a tile or a row in the favorites › Rename. The name shows only for the favorite (the folder keeps its own name everywhere else); an empty name brings the folder's name back. (#259)
- Removing the Recycle Bin from the sidebar now says it's on the Home page, next to the drives. (#31)
- Favorites, This PC and Network in the sidebar can each be collapsed by clicking their heading; Arke remembers which ones are collapsed.
- Home shows your favorite tiles, the same ones in the same order and with the same names as at the top of the sidebar, instead of a fixed set of folders. (#173)
- Icon views show the first page of a PDF as its thumbnail. (#33)
- The preview pane and Quick Look draw SVG images, and show what a plain .gz file holds: the name and size of the file inside, and its text when it is small. (#174)
- Drag the boundary between the preview and its details in the preview pane to resize it; double-click it to reset. (#174)
- You can now sign in to a WebDAV server over plain http after allowing it for that one location; Arke warns that the password goes over the network unencrypted. (#252)
- A setting chooses what closing the last tab does: close the window (the default) or show Home in that tab. (#253, #255)
- With "Open items with a single click" on, resting the pointer on an item selects it, as in File Explorer. (#46)
- Home hides its recent files when "Show recently used files" is off in Windows. (#92)
- Launchers and scripts (ALTRun, Listary, AutoHotkey, PowerShell) can read Arke's windows, tabs, folders and selection, open a folder with items selected, and run commands, through one JSON interface: `WM_COPYDATA` to a window of class `ArkeWindow`, or `arke.exe --api`. Commands that change files are not available. See docs/integration.md. (#193)
- Folders pinned to Quick Access in File Explorer now also appear in Arke's favorites. If you had already arranged your favorites, only folders you pin from now on are added. Arke doesn't change Windows' Quick Access. (#45)
- Finished operations no longer pop up a notification; they are listed in the operation center. A progress notification appears only for operations that take more than a couple of seconds. Moving to the Recycle Bin still offers Undo, and failures still show. (#266)
- Icons and thumbnails go up to 256 px with the size slider or Ctrl+mouse wheel, past extra large. (#267)
- Right-clicking with Shift held adds the Windows commands that appear only then (such as Open PowerShell window here) to More options, as in File Explorer. (#272)
- On Home, favorites can be dragged to reorder them (the sidebar follows) and have the same right-click menu as in the sidebar; drives and recent files get right-click menus too. (#173)
- Drives in the sidebar and on Home get a drive menu: copy path, open in Terminal or File Explorer, eject, Format, Disk Cleanup and Properties.
- The collapsed sidebar no longer opens on hover unless turned on (right-click the column, or in Settings); when on, it opens only once the pointer rests still on the column, so heading for a drive or tab and clicking it no longer opens it.
- Arke is now available in Japanese, German, Spanish and Brazilian Portuguese. It follows the Windows display language, or pick one in Settings.

### 修正

- Deleting on a `subst` drive, or on a drive where the Recycle Bin is turned off, now asks in Arke before deleting permanently, instead of Windows asking behind the window.
- Deleting something too big for the Recycle Bin now asks in Arke whether to delete it permanently, instead of Windows asking behind the window; the rest goes to the bin right away.
- Grouped Details keeps its sections when a folder is expanded in the list; the folder's items stay under it, in its section. (#279)
- Context menus and dropdowns have a smaller, softer shadow, closer to Windows' own menus. (#275)
- Pinned Windows commands that come from the registry (such as Git Bash Here) or from apps like Windows Terminal, VS Code and Zed now show and run as soon as the menu opens, instead of waiting for the whole Windows menu. (#278)
- Dragging favorites in the sidebar: a favorite takes the shape of where it is, a tile over the tiles and a row over the list, and both make room for it as it moves; while it is a tile, the list shows where it can go, and while it is a row, the tiles do. Let go where nothing takes it, it goes back where it was, and Undo after dragging it out puts it back there too. Clicking a favorite no longer scrolls the sidebar down to the folder tree.
- Properties counts a folder's or drive's space much faster: from the search index in one pass when it follows that drive (a whole drive in well under a second), otherwise walking with four threads (about 2.6 times faster on a whole drive).
- When the search index doesn't cover a drive, Properties counts the drive from its file table through the index service, the way WizTree does (C: drops from over a minute to seconds). For a big folder, the file table takes over a walk that has been running as long as reading the table took last time on that drive, and whichever is done first is shown; the other stops at once, so a small folder never waits for the table. On a hard disk the walk hands over to the table instead of both reading at once.
- Extracting a password-protected ZIP says the archive has a password instead of calling it damaged. (#282)
- In text boxes, including renaming, a double-click selects a word and a triple-click selects everything. (#284)
- In Settings, the + and Browse button for adding a program to Open with line up with the text box. (#281)
- The preview pane keeps a folder's or archive's details (type, dates, location) below its contents instead of showing them only until the contents load. (#290)
- Ctrl+click a folder in the sidebar, on Home or in the address bar to open it in a new tab in the background, or Ctrl+Shift+click to switch to it; in the file list, where Ctrl+click selects, Ctrl+double-click does the same. Middle-click also works in the address bar now. (#291)
- A pinned command from an app's own submenu in "Show more options", such as NanaZip's or WinRAR's "Extract here", now shows right away like other pinned commands instead of waiting for the whole Windows menu. (#283)
- With "Open folders in Arke" on, a File Explorer window opened by another program (a launcher opening the Recycle Bin, `explorer.exe <folder>`) is taken over about half a second after it appears, instead of staying on screen for up to two seconds. (#285)
- Sorting by size works out folder sizes from the top of the list down, instead of in a random order where one slow folder could hold up the rest.
- A tab dragged onto another Arke window goes to the window under the pointer, also where windows overlap or screens use different scales; a window covered by another program no longer takes it.
- Properties counts `C:\Users\Default` instead of showing 0, and a count that misses other people's profiles you can't read (a drive, `C:\Users`, someone else's profile) now says "at least". On a spinning disk, folders are counted from the drive's file table in one sweep instead of walking them first (walked only when the table can't count them), and folders the file table can't count are no longer read from it for nothing. "Where the space goes" is there from the moment Properties opens, filled in when the count is done, instead of appearing all at once.
- A damaged PDF can no longer stall or crash Arke while a folder's thumbnails load. Extracting a zip with some password-protected files now fails up front instead of leaving a half-extracted folder. A file named just `.gz` shows a name in the preview, and the preview details show the modified date once instead of twice.
- The menus of folders in the sidebar and on Home now match: favorites (tiles, list rows and Home cards), folders in the tree, drives and network places have the same rows in the same order, with Open in Terminal, Open in Windows File Explorer, Copy path and Properties for every folder. These menus also look like the file list's: an icon on each row, keys on the right (Ctrl+click for "Open in new tab"), and lines between groups. Drive names keep their letter when cut short, a drive's free space has a tooltip, and the "Add to favorites" spot is no longer cut off. Dragging a favorite between the tiles and the list shows where it can go only in the other part, and the spot it will land on stays put as it gets there; the part it left just closes up. Rows of the list slide aside to make room for it, as tiles do, and picking one up with the tiles scrolled out of sight no longer pushes the list down. When the sidebar scrolls to the current folder, it no longer leaves a row of tiles cut in half at the top.
- Working in a folder inside a favorite or a pinned folder, the sidebar stays on the favorite instead of scrolling down to the folder under This PC (#307). A new switch in Settings, under "Tab position" with the other sidebar options, stops This PC from opening to the current folder (#299).
- Names starting with a symbol such as `_` or `(` sort before names starting with a digit, as in File Explorer (#311).
- Pinned commands from third-party menu extensions (such as 7-Zip) show as soon as the menu opens, where they showed for the same kind of item before, instead of waiting for the extension to load. One the extension doesn't add this time goes away once it answers. Pinned commands in a cascading menu made in the registry (as context menu managers make them) no longer wait for the whole Windows menu either: they show right away and run on their own, including ones an earlier version had left to the whole menu. A command learns where it comes from as soon as it is pinned, so it shows quickly from the very next menu. (#278)
- In a narrow window, the column chips in Settings › Sorting and view wrap onto more lines instead of squeezing the card's title to a letter a line (#313).
- Removable drives (USB disks and sticks) show their name, as in File Explorer, instead of "Removable Disk" (#315).
- With tabs in the sidebar, drag the line between the folders and the tabs to give either more room, as with Firefox's vertical tabs; Arke remembers it, and double-clicking the line shares the room by itself again.
- Dragging a favorite between the tiles and the list: it changes shape smoothly, with a little spring, a tile and a row now look alike, a tile taken to the list and brought back to its empty place turns into a tile again, and list rows no longer trade places back and forth under a pointer resting between them.
- The preview no longer draws pictures an SVG points to outside itself when the tag has a namespace prefix; drive format errors are translated; a pinned registry command keeps working beside a cascading menu that has a command of the same name.

## 0.7.3 (2026-11-20)

### 修正

- Network folders on a computer whose name isn't in English letters (Chinese, for example) open again instead of reporting "Can't find a server" and retrying. A server whose name Arke can't look up itself is no longer called unreachable before Windows has tried it. (#262)
- With folders expanded in the list, dropping onto a file inside an expanded folder puts the items in that folder, not in the folder above it. (#260)
- Two-finger scrolling on a touchpad works right away over an Arke window you haven't clicked, instead of only after a click. (#258)

## 0.7.2 (2026-11-20)

### 修正

- When a network server can't be reached, the message no longer gets cut off: it now gives only the reason, which already names the server.
- Show settings file (Settings › About), and saving a problem report as a file, now show the file in Arke instead of File Explorer.
- Open with… works on Windows 10 again: it showed "No program is associated with the type of file" instead of the list of apps (#239).
- The log no longer fills with harmless errors each time a menu or the Properties window closes, so problem reports show the errors that matter.
- While a folder is loading, the bar below the path no longer shows the item count of the folder you came from.
- Tooltips no longer start under the tip of the mouse pointer, where the arrow covered part of them; they show below it like in File Explorer. The sidebar button's tooltip sits under the button like Back's and Forward's. (#246)
- Opening a network location Windows already knows is unreachable now says so with Retry, and opens it once the server is back, instead of showing an error number.

## 0.7.1 (2026-11-19)

### 修正

- Dropdowns in Settings open right under their button again, as wide as it, instead of a button's height lower, and open on the right monitor when the button sits across two monitors. A search filter's menu lines up with its button, and clicking anywhere on that button closes it. The › folder menus in the address bar open under the bar, or above it near the bottom of the screen. Menus and dropdowns opened with the mouse only highlight the option under the pointer; the arrow keys still start from the current one.
- A file could get stuck to the pointer after opening it, when the program it opened in took the mouse button's release, and every click afterwards moved it. A drag now ends as soon as the button is no longer down, and Esc always cancels it.
- Pasting files copied in a Remote Desktop session, an Outlook attachment or a file inside a zip folder now works instead of saying the clipboard has no files. (#221)
- The preview pane now scrolls sideways for wide spreadsheets and CSV or TSV files, with Shift+wheel, a sideways swipe or a scrollbar along the bottom, while the normal wheel still scrolls up and down.
- Files whose type has its own icon, such as AutoHotkey scripts, no longer show up with a tiny dot instead of the icon.
- The release notes shown before updating now use the interface language, as What's new does after the update.

## 0.7.0 (2026-11-19)

### 新機能

- "Show more options" on a folder's empty space now lists "Give access to" with its items, as File Explorer does, and no longer waits about 1.5 seconds for it. Windows submenus that fill only when opened are kept and filled when you open them. (#129)
- Files dragged in from programs that don't keep them on disk, such as Outlook attachments and messages, images from a browser, or files inside a zip folder, are now saved into the folder they are dropped on, with progress and Cancel in the operation center. (#206)
- Network shares in This PC search are much faster to index and to search: folders are listed several at once in large batches, a daily rewalk lists again only the folders that may have changed, and searching names or file contents below an indexed share takes the files from the index instead of walking the share. Results show up while the first walk is still running. A NAS's snapshots are skipped wherever they show up, and a share opened both as a mapped drive and as `\\server\share` is indexed once.
- Emptying the Recycle Bin and deleting items from it permanently now run as Arke's own operation, with no Windows dialogs: progress and Cancel in a toast and the operation center, and items that can't be deleted are named while the rest still go. Items Windows reported as "Item Not Found" (names ending in a period, data already gone) are now removed.
- A pinned tab keeps its folder: opening another folder from it (a subfolder, the address bar, the sidebar) opens a new tab next to it instead, and Back from that tab returns to the pinned one
- Opening a folder in a new tab switches to the tab already showing it instead of opening a second one; "One tab per folder" in Settings turns this off, and Duplicate tab still makes a copy
- A tab's right-click menu can pin its folder to the sidebar, or unpin it when it's already there
- A setting for what Ctrl+T does: the Go to folder box, a new tab with Home, or a new tab on the current folder (#90)
- Right-click the Back or Forward button to list the folders behind or ahead, and pick one to go there in a single step (#152)
- Mapped network drives, recent network places and saved remote locations can be renamed: right-click one in the sidebar or on Home and choose Rename (or press F2 while it is open). The name is kept in Arke only, so Windows' own drive label is never changed, and it shows in the sidebar, Home, the path bar, tab and window titles and the search scope. Leave the name empty to get the default one back.
- Text boxes now have a right-click menu with Undo, Cut, Copy, Paste, Delete and Select all, in the rename box and while editing the address. Ctrl+Z undoes typing in a text box.
- Single window mode, on by default: folders from other apps, Win+E and starting Arke again open as a tab in the window you used last ("Open in new window" still opens one). Last tabs now remembers every open window, not only the last one closed, and brings them all back.
- The path bar now fills the title row up to the search box: click its empty part to type a path, drag it to move the window, or double-click it to maximize. The search box grows with long text instead of cutting it off, and with the preview pane open, the gap before it lines up with the preview's divider. (#120)
- Updates now download quietly in the background and install the next time Arke restarts: when you quit it, when Windows restarts, or after half an hour in the background with no window open. Instead of a pop-up, the Settings entry in the sidebar shows "Restart to update"; nothing installs while files are being copied, and nothing downloads on a metered connection.
- Add an interface scale (80% to 150%) in Settings under Appearance, and let you resize the sidebar by dragging its right edge (double-click the edge to reset). (#204)
- Ctrl+Shift+P opens a command palette: search any Arke command by name, see its shortcut, and press Enter to run it (typing > in the Ctrl+T box does the same). Settings has a new Keyboard shortcuts page where you can record your own key for a command, swap it with a command that already uses it, and reset one or all.
- Menus now open in windows of their own, like Windows menus: context menus and their submenus, the tab, sidebar and history menus, the edit menu of text boxes, the address bar's folder menu, the Recycle Bin menu and the dropdowns in Settings. Near the edge of the window they are no longer squeezed and can reach past it up to the edge of the screen, and a submenu that doesn't fit on the right opens left of its own menu instead of jumping past all open menus.
- Properties is now Arke's own wide window (Alt+Enter, or Properties in the menus): a picture or icon with quick actions on top, and two columns of cards for the general facts, times, attributes and security (unblock, SHA-256 on demand), and for folders, drives and several items a bar showing where the space goes. Narrow windows fall back to one column. Everything applies at once, and a button opens Windows' own Properties for the rest.
- Drag a tab out of the tab list or the tab bar to open it in a new window where you drop it, with its split view and back/forward history; drop it on another Arke window to move it there. This works with single window mode on too.
- Drag files and folders onto a tab, in the sidebar or the tab bar: the tab comes forward after a short hover, and dropping on it moves or copies them into its folder, with the same keys and drop label as dropping on a folder. (#32)
- Folders now go in the sidebar's favorites: "Add to favorites" in a folder's or a tab's right-click menu (the tiles first, then the list below), or drag a tab, or a folder from Arke or File Explorer, onto the tiles or the list, where a mark shows where it goes. The list below the tiles is now called Favorites, and "Pin" is only for tabs.
- New top bar: the search box sits centered in the title row and searches the active pane, and each pane has its own row with Up, its path bar, its filter and its view buttons. Split view keeps a separate filter per side, shown on that side as a solid chip, and in a narrow pane the selection's buttons fold into a "⋯" menu. With tabs on top, the title row stays on top and the tabs go under it, as in VS Code. (#216)

### 修正

- The active split pane is marked by a thin accent outline instead of a tint, the pane row no longer repeats the filter query, and a narrow search box shows a short placeholder.
- Sorting by Type now follows the type name shown in the column, as in File Explorer, instead of the extension. Types Arke has no name for show the name Windows has for them (such as "AutoCAD Drawing"). Files whose registered icon is the file itself now show it.
- While a video's preview frame loads, the preview pane and Quick Look now show the same pulsing picture placeholder as images, instead of text-like bars.
- The window title now follows the active tab: switching back to a tab no longer leaves the other tab's folder name in the title and taskbar.
- Sorting by size no longer keeps reordering the list while folder sizes are being worked out: rows stay put and the list reorders once, when every size is known.
- Settings no longer go back to the defaults when the settings file is read slowly (such as `%APPDATA%` on a network drive) and a folder was opened meanwhile. Windows on a second screen reopen there instead of on the main screen.
- Opening a saved workspace no longer opens a second copy of a pinned tab when the folder is spelled differently (another letter case or a trailing backslash).
- The "Open folders in Arke" setting now says that it also makes "Show in folder" in other programs (browsers, editors) open Arke. (#215)
- Text boxes now work by word with Ctrl: Ctrl+Left/Right moves, Ctrl+Shift+Left/Right selects, Ctrl+Backspace/Delete erases, and Shift+Home/End selects to either end. In a path each folder name is a word. (#219)
- The outline of the current folder's tile in the sidebar is no longer cut off at the edge. (#220)
- Extracting an archive that breaks off partway no longer leaves a damaged copy of the file it stopped in. On Windows 10 this happened with RAR archives that Windows' own reader can't fully decode; Arke now says so instead. Cancelling an extraction also removes the file it was writing. (#229)
- In Settings › Appearance, interface scale and list density are now two named rows of their card instead of two unnamed dropdowns side by side. (#230)
- With tabs on top, tabs that don't all fit now scroll sideways (with the mouse wheel too) and the active tab is scrolled into view, instead of the last ones being cut off and out of reach.

## 0.6.2 (2026-11-18)

### 修正

- Files of types Arke has no icon of its own for, such as CAD drawings (.dwg), show the icon of the program registered for them, as in File Explorer, also on network shares
- Mapped network drives are named like File Explorer, "share (\\server)" or your own label, instead of all being "Network Drive".
- Changed the file operations button icon to a history icon so it no longer looks like a pending checkmark
- Open with… now opens the same Choose another app dialog as File Explorer, so you can pick Always to keep using that app for the file type
- A folder name too long for the address bar is cut off with an ellipsis instead of running over the title bar next to it
- Files dragged from one folder to chat apps such as WeChat carry the same shell data as a drag from File Explorer: the folder and its items, instead of full paths under the desktop
- Settings now offers "Space opens QuickLook" whenever QuickLook is running, portable and Microsoft Store copies included, and finds QuickLook installed in a folder chosen during setup
- Dragging a file out of an Arke window that is behind another program no longer brings Arke to the front, so a maximized Arke doesn't cover the chat window the file is dropped in; as in File Explorer, Arke comes forward when you click in it
- Pictures opened from Arke in the Photos app can go to the previous and next picture of the folder with the arrows, in Arke's sort order, as when opened from File Explorer

## 0.6.1 (2026-11-18)

### 修正

- A command pinned to the top of the context menu from "Show more options" now shows right away instead of waiting for every extension in the Windows menu: its extension is read on its own. The first menu after pinning learns which extension that is. How long each extension takes is written to the log, to find a slow one. (#129)
- The background process that reads the Windows context menu is replaced after 100 menus, so threads that some Windows extensions leave behind on every menu (Work Folders) no longer pile up while Arke runs for days.
- Mapped network drives that Windows hadn't reconnected after a restart open again, like in File Explorer
- With New windows open to set to Last tabs, a window opened while Arke is already open starts on Home instead of the user folder (#178)
- Building the search index takes less memory at its peak, and memory held for changes is given back once they're folded into the index
- Checking for updates works where many people share one address (school, office, café): when GitHub's limit for its API is used up, Arke reads the releases page's feed instead (#183)
- Commands that apps add only to the menu of a folder's empty space, such as Everything's "Search Everything...", run again instead of saying no app is associated (#184)

## 0.6.0 (2026-11-17)

### 新機能

- The sidebar collapses to a narrow column of icons with Ctrl+B or the button at its top: Home, quick access, the pinned folders, the Recycle Bin and the Shelf, the drives (as C:, D:...), back and forward, the vertical tabs and Settings stay one click away, with their names on hover. Resting the pointer on the column opens the full sidebar over the content until you move away; right click the column to turn that off. Arke remembers which way you left it. (#91) (#122)
- Click the name of the selected item once more (not a double-click) to rename it, like File Explorer. (#89)
- Videos show a frame as their thumbnail in the icon views, the same picture File Explorer shows (from Windows, so formats work as they do there). It is made in a separate background process, so a damaged video or a misbehaving codec can't slow down or crash Arke. (#36)
- Thumbnails are kept small and compressed in memory and on disk, so a folder of pictures you've seen before fills at once, even after restarting Arke, and scrolling back never blinks. Big folders use far less memory: scrolling through 3,000 pictures now takes about half of what it did. Settings › Files and folders shows the cache's size next to Show thumbnails, with a button to clear it. (#95)
- The preview pane shows a file's name, type and dates in full, wrapping them in a narrow pane instead of cutting them off, and also lists its size and creation date. In Quick Look (Space), a name too long for the title bar shows in full on hover.
- In Quick Look (Space), Ctrl+wheel (or Ctrl+= and Ctrl+-, Ctrl+0 for 100%) makes text, Markdown, Word documents, sheets, slides, archive and folder listings and PDF pages larger or smaller; the zoom stays while you move between items. On a PDF or presentation the wheel turns the pages, scrolling a zoomed-in page to its end first. Images still zoom with the wheel.
- With QuickLook installed, Settings offers "Space opens QuickLook" next to the preview pane switch: Space then previews the item in QuickLook instead of Arke's quick look, and Space again closes it.
- Columns view columns can be resized: drag the divider on a column's right edge, or double-click it to fit the column to its longest name. The widths are remembered for every folder, and names cut off by a narrow column show in full on hover
- The preview pane scrolls through every page of a PDF and lists every slide of a PowerPoint file, not just the first
- In a split tab, the context menu of files and folders has "Copy to other pane" (Alt+C) and "Move to other pane" (Alt+M).

### 修正

- The report text in Report a problem scrolls with the mouse wheel before the page does, and shows a scrollbar
- Details columns fit beside the preview pane again: the Name column narrows to make room for the other columns, so the last column is no longer cut off at the preview pane's edge
- Dragging files onto a window that sits on top of Arke, such as a launcher toolbar or an always-on-top window, now drops them there instead of moving them into the folder underneath in Arke. (#128)
- Searching a network location no longer walks a NAS's snapshot, recycle bin and thumbnail folders (such as Synology's `#snapshot`, `#recycle` and `@eaDir`), and stops at 2 million items. On a share with snapshots, indexing could run for hours, keeping a CPU core busy and Arke's memory growing.
- Arke stays quiet while nothing changes: an idle, minimized or tray-only Arke no longer redraws on every display refresh (it used to wake up more than a thousand times a second). With no window open it also frees its thumbnail memory and runs at background priority, and the progress ring of file operations costs less to draw.
- Sending thousands of loose files to the Recycle Bin at once is much faster, and Cancel now stops it.
- Rebuilding the search index also waits while Windows Energy Saver is on, including when plugged in, and follows it turning on and off.
- Thumbnails of large photos use far less memory: JPEGs are decoded at a reduced size, and big images are decoded one at a time.
- The helper process behind More options no longer wakes up 33 times a second while idle.
- Searching this PC no longer indexes a subst drive, or a second letter for the same drive, a second time.
- When many files change, the search index folds the changes in instead of reading the whole drive again, which on a busy drive used to take tens of seconds about every hour. The log now says why each full rebuild happens.
- The search index saves its progress less often, cutting its disk writes on busy drives to about a quarter.
- The background index service waits for changes instead of checking every 300 ms, and runs in efficiency mode with low memory priority.
- Typing in this PC search no longer starts a thread per CPU core for every keystroke, and a query that was typed over stops instead of running to the end.
- Folders that get thousands of new files at once, such as an extracted archive, now show them instead of keeping the old list
- Folder sizes use far less CPU: only folders on screen are measured, recent results are reused when you go back or into a subfolder, and at most two folders are measured at once
- Open tabs no longer wake up 20 times a second each to watch their folder
- Large folders take many changes at once without listing the whole folder again
- Settings › Search no longer has the change journal size: Windows can make a drive's journal larger but never smaller again, and Arke doesn't need a larger one. If you made one larger, docs/change-journal.md explains how to go back. (#150)
- In Settings › Search, the mouse wheel now scrolls the page while the pointer is over the dimmed sections shown when whole-PC search is off.
- Search no longer finds files from a folder that was deleted and made again, or replaced by another folder of the same name (as build tools and app updaters do).
- Search no longer misses changes when its folder watch overflows soon after a rebuild, or when the search service loses its place while the index is being updated: the rebuild now follows instead of being skipped. When the change journal keeps getting deleted (some cleanup tools do this), rebuilds are spaced further apart.
- When the search service was installed by an earlier version of Arke, Settings › Search offers to update it: Arke updates don't replace the service's own copy, so it kept running the old version.
- In a short window, the preview pane gives the preview less height so the file's name and details below it stay inside the window instead of being cut off at the bottom.
- Going back up to a folder sorted by size keeps the folder you came from in its place while its size is computed again, instead of moving it to the end. (#161)
- Updating the search service from Settings no longer fails with "file in use" while the service is running.
- The sidebar slides when it collapses or expands with Ctrl+B, and a row cut off at the bottom of the sidebar's places or tabs is dimmed so it reads as more below.
- Polish for the new 0.6 features: the sidebar opened over the content slides in and fades out, and stays open when the pointer comes straight back; a flick into the top-right corner of a maximized window lights Close up; videos show a frame in the preview pane and Quick Look; in a short window a PDF's pages fit the preview and its details get a scrollbar; PDF pages still rendering pulse; the column view's parent column no longer squeezes the current one out in a smaller window; and the "more items" line follows Quick Look's zoom.
- Moving items to the Recycle Bin no longer shows more items processed than were selected. When a folder had a file in use or Windows asked about deleting it permanently, the count could go past the selection.
- Opening many vertical tabs no longer squeezes the sidebar's places (This PC, Network): the tab list gives way first, down to three tabs, and scrolls. Only when the window is too short for that do the places shrink too.
- Collapsing and expanding the sidebar crossfades between the full sidebar and the column of icons while it slides, instead of switching from one to the other at the end.
- Floppy disk drives (A:, and USB floppy drives) are listed under This PC and on Home like File Explorer does, with or without a disk in them, and are never read just to show the list. Removable drives left out for having no disk are now noted in the log. (#125)
- Files dragged in from 7-Zip, NanaZip and other archive managers arrive: Arke asks the source for them again when they are dropped, which is when such an app extracts them, and takes them before it deletes its temp copies. (#168)
- An archive's preview lists each folder right before its contents, folders before files and names in order, like File Explorer; folders an archive only names in paths are listed too.
- When the window is maximized, the top-right corner of the screen and the top edge above the window buttons now hit those buttons, so flicking the mouse into the corner and clicking closes Arke, as in other Windows apps.
- Context menus and submenus open faster: a short fade in place instead of sliding in.

## 0.5.2 (2026-11-16)

### 修正

- Uses much less memory on integrated graphics: a maximized window no longer keeps about 70 MB of drawing buffers it rarely needs.
- This PC lists cloud folders the way File Explorer's navigation pane does: a provider that registers a sync root for every synced folder (like Nutstore) shows only the folder it pins there. (#93)
- Closing Settings, Home or another page that opened in its own tab goes back to the tab it was opened from, not to the tab next to it.
- A filter menu in the search panel (Type, Size, Date modified) now closes when you click anywhere outside it, including blank space in the panel.
- Files dragged out of Arke now carry the same item list as File Explorer's drags, so apps that read only that (such as shortcuts on launcher toolbars) receive them. (#109)
- A context menu or submenu (such as More options) taller than the window is no longer cut off: it stays inside the window and scrolls, and the arrow keys scroll to the highlighted item. (#114)
- Report a problem opens GitHub's bug form with your version, Windows build, settings and the latest log lines already in it, so there's nothing to paste. A new Show log file button opens the log itself.
- Arke now always opens where Settings › Startup says (Home, last location or last tabs). Started with no folder, it could stay on the user folder when its settings were read faster or slower than usual. (#116)

## 0.5.1 (2026-11-16)

### 修正

- Ctrl+W on the last tab closes the window, like File Explorer, instead of showing Home first. A window closed on Home opens on Home again when its tabs are restored. (#98)
- After Arke updates itself, it reopens with the tabs you had open.
- On Home, Settings, the Recycle Bin and What's new, Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+L, Alt+Up and Alt+Left/Right work: the page steps aside (a tab opened just for it closes) and the key acts on the folder. (#77)
- Pressing Enter on a folder in the search results opens it with the cursor in the list, instead of leaving the search box focused with its options open. (#76)
- A long file name no longer makes the context menu very wide: Compress to and Extract to shorten it in the middle and keep the extension. (#87)
- The search options panel is tidier: everything lines up on one edge, the scope and filter sections are spaced apart, and Search file contents is lighter, clearly off when it can't be used.
- With Home or Settings open, the sidebar no longer also marks the folder under it as the current location, and clicking that folder in the sidebar now opens it. (#98)

## 0.5.0 (2026-11-15)

### 新機能

- Markdown previews now look like a README on GitHub: bold, italic, code and links (Ctrl+click to open), headings, nested and task lists, quotes, tables and highlighted code blocks. In Quick Look, Markdown and Word documents sit on a page. The preview pane shows the item's type and size under its name, buttons to open it, choose the app, copy its path and see its properties, and the rest of its details below, each with an icon; long locations wrap. Tooltips are lighter.
- The dark theme is calmer: a near-black background and softer text, also with Mica on. Selected rows stand out the same with every accent color.
- Swipe left or right with two fingers on a precision touchpad to go back and forward, like in a browser. A mouse wheel tilted sideways doesn't, and Settings › Files and folders can turn it off. (#70)
- Settings › Appearance › Theme has Dark gray, the dark theme of Arke 0.4, next to the new near-black Dark.

### 修正

- Clicking inside the rename box now moves the caret instead of ending the rename, and double-clicking there no longer opens the file. (#69)
- Text and CSV previews no longer come up empty when the file breaks lines with a lone CR (like old Mac Excel exports), or has form feeds, vertical tabs or NEL characters in it. Those now start a new line.
- Declining Windows' approval prompt while updating an Arke installed for all users no longer closes Arke. It stays open, the update notice says the update didn't happen and offers Try again, and Settings › About shows "Not updated".
- Win+E now opens Arke the same way starting it does, following "New windows open to" (your last tabs when it is set to them), instead of always opening Home. (#73)
- Fixed a rare crash: if the text in a box changed while you were selecting in it with the mouse (for example Tab completing the path bar during a drag), the next key you pressed could close Arke.
- Markdown previews no longer come up empty for files saved with lone CR line breaks, and a paragraph with form feeds in it no longer disappears.
- Search across the PC lists files added since indexing in a fixed order when they match equally well, so the same results stay on top.
- In a short window, the vertical tab list no longer disappears below the places in the sidebar: both parts scroll on their own and at least three tabs stay in view.
- Back from a folder opened from Home now returns to Home, like a browser, and back on Home shows the folder it was opened from. (#70)
- Removing one copy of Arke while another is installed or running (say a portable copy next to an installed one) now removes only that copy. The search service, settings, saved passwords, index and the other copy's folder handling stay, and the other copy keeps running.

## 0.4.0 (2026-11-14)

### 新機能

- After an update, Arke opens a What's new tab once, in your language, and Settings › About shows it again; a found update gets a notice with its notes and Download, the tray menu offers it, and Arke checks again every hour while it keeps running
- Ctrl+K searches the whole computer, like Ctrl+F for this folder and Ctrl+Shift+F for its subfolders
- Arke now has an installer: arke-<version>-setup.exe installs it for your account without administrator approval (or for all users), adds it to the Start menu and Settings › Apps, and updates through the installer. (#56)

### 修正

- Report a problem also says who handles folders and Win+E right now (Arke, File Explorer or another program), to find out why Win+E opens File Explorer on some PCs (#34)
- The first-run card stays in the bottom right corner instead of covering the sidebar when animations are on
- Switching the update channel in Settings now checks that channel right away, instead of showing the old channel's result until the next check.
- Win+E opens Arke again on PCs where Windows now sends it straight to File Explorer: while Arke runs in the background it takes Win+E with a keyboard hook that only reacts to E with a Windows key held. (#34)
- Quitting Arke no longer leaves its context menu helper running for another 20 seconds, and arke --quit now waits until Arke has exited.
- When antivirus software stops the new version from starting after an update, Arke now puts the previous version back and says so, instead of leaving an exe that can't start.
- Building on Linux or macOS now stops right away with a clear "Windows only for now" message instead of a proc-macro error. (#57)

## 0.3.0 (2026-11-13)

### 新機能

- Back and forward cross tabs in the order you went: once a tab is back at its first folder, back returns to the tab you came from; a setting keeps them within the current tab
- Fast Recycle Bin: on local drives a folder goes to the Recycle Bin at once (20,000 files in about 0.25 s instead of 40 s) and restores as usual; anything else is left to Windows, and it can be turned off in settings

### 修正

- Mouse back and forward buttons work anywhere in the window, not only over the file list
- Going up or back selects the folder you came from also when its name differs in case or you go back more than one level
- Renaming in the icon views shows the name again instead of an empty sliver

## 0.2.0 (2026-11-13)

### 新機能

- Folders opened from other apps open as a tab in the window you used last, with a setting to keep opening new windows
- Win+E and the File Explorer icon keep opening File Explorer unless you turn on the new "Win+E and the File Explorer icon open Arke too"

### 修正

- Long text in a text box scrolls to keep the caret in view instead of running past the edge
- File Explorer started from the taskbar or Start is no longer moved to Arke by "Open folders in Arke"
- "Show in folder" from Edge, Chrome and VS Code selects the item instead of hanging for 20 seconds, also in a folder that is already open
- Clicking the notification area icon brings back the open window instead of opening another one
- Closing the last tab leaves the window on Home; closing Home then closes the window
- Turning off "Open folders in Arke" fully undoes the registration of a release exe (arke-<version>.exe); before, its values were left behind as another program's

## 0.1.1 (2026-11-12)

### 修正

- Changing the NTFS change journal size no longer fails with exit 1
- Release exes come with a build provenance attestation: check one with `gh attestation verify`

## 0.1.0

First public release.

- **Never freezes.** Listing, sorting, thumbnails, folder sizes, search and file operations run
  off the UI thread, so slow network shares and folders with 100,000 files stay smooth.
- **Search everything as you type**: this folder, its subfolders or the whole computer, from an
  NTFS index built in seconds (optional background service), with type, size and date filters
  and search inside files, including PDF and Office documents.
- **Many folders at once**: vertical tabs you can pin and save as workspaces, split view with
  synchronized browsing and folder compare, spring-loaded folders and a shelf.
- **Views and previews**: details (with folders that expand in place), icons at any size and
  columns; a resizable preview pane and Quick Look for images, PDF, Word, Excel, PowerPoint,
  code, Markdown and archives.
- **Files**: Windows' own copy engine with undo and redo, a per-drive queue, batch rename and
  archives (zip, 7z, tar, RAR). A delete that fails names the file and the program holding it,
  with Retry, and the rest of the selection still goes.
- **Places**: network shares that fail fast, OneDrive and other cloud folders with sync status.
- **Clean to remove**: an optional Start menu shortcut, and Settings › About › Remove Arke from
  this PC (or `arke --uninstall`) takes away the search service, shortcuts, saved passwords, the
  jump list, Arke's data and the exe.
- **Report a problem** hides your account, profile folder, computer and server names (and by
  default file names), and shows the exact text before it is copied or saved.
- Light and dark themes, accent colors, screen reader support, English, Simplified and
  Traditional Chinese, x64 and ARM64. No telemetry, one exe, and apart from the optional search
  service no registry writes unless you turn on "Open folders in Arke".

Experimental in this release (tested with automated tests and local test servers, not yet widely
in real use; feedback in issues is welcome):

- Opening folders in Arke instead of File Explorer (Settings › Startup)
- SFTP and WebDAV locations
- "Syncing" and "not synced" cloud badges
- Handing copies and moves to TeraCopy
- Releasing a drive when another app ejects it
- The ARM64 build (cross-compiled, not yet tested on real ARM hardware)
