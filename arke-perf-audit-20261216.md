# Arke ペイン内タブ変更のパフォーマンス監査（2026-12-16、静的・読み取り専用）

対象: branch `pane-tabs`、HEAD `fefa371`、base `bed81cd`（v0.13.1）。範囲は `git diff bed81cd..HEAD` のみ。ビルド・テストは実行していない（静的監査）。背景資料は `PANE-TABS-PROGRESS.md` と `arke-stage5-design-20261216.md`。なお進捗文書が参照する `arke-pane-tabs-research-20261216.md` はリポジトリ直下に存在しなかった。

表記の基礎: `T` = 両ペインのタブ総数、`H` = 開いている Home ページ数（表示中とは限らない）。影響の大きさは原則として推定（毎フレーム×N等の根拠を示す）であり、実測ではない。

## 結論

通常のタブ数（数〜十数）での実用を直ちに壊すような問題は見つからなかった。両ペイン常時表示による描画コスト増（従来の非分割時と比べて概ね2倍）はこのモデルの設計そのものであり、不可避のコストとして扱うのが妥当である。

ただし、毎フレーム実行されるパスに「変更なし判定のための全タブ深いクローン」（指摘1）と、区切りドラッグ中にセッション保存チェーンが毎マウスムーブ発火する経路（指摘2）があり、いずれも安易に直せる。Home を両ペインで表示したときのお気に入り再構築の二重化（指摘4）と、統合APIのフォーカスペイン重複構築（指摘5）は、条件が重なったときに無駄が目立つ。`shows_at` の O(1) 化（指摘3）は1行級の直しで複数箇所を同時に安くする。

## 指摘事項

### 指摘1: セッション変更なし判定が毎フレーム全タブ分を深くクローンする

- 場所: `crates/app/src/workspace/render.rs:79`（毎フレーム `save_session_if_changed`）→ `crates/app/src/workspace/session_save.rs:130`（`session_matches` が `saved.pane_groups()`）→ `crates/app/src/settings.rs:657-664`（`pane_groups()` が v2 の場合に両グループを `group.clone()`。タブごとの `PathBuf`、`name: String`、`expanded: Vec<String>`、`other: Map` まで複製される）
- 何が起きるか: スタートアップ完了後、セッションが保存済みの通常フレームでは「何も変わっていない」ことを確かめるためだけに、タブ総数分のセッション構造体を毎フレーム新規確保・複製している。`session_matches` 冒頭のコメント（`session_save.rs:125-127`）が謳う「スナップショットを構築せずに歩く」最適化の目的がここで崩れている。base では `saved.tabs` をその場で歩いており、このクローンは新規。
- 影響の大きさ: 推定。毎フレーム × T タブ ×（パス文字列＋Map等）の確保。タブあたり少なくともパス分の確保があり、T=20なら20個級/フレーム、60fpsで千個級/秒。GC ではなく確保とコピーのコストであり、タブ数が増えるほど線形に増える。ウィンドウごとに発生する。
- 直す難易度と直し方: 易。借用アクセサ（例 `pane_groups_ref() -> [&[SessionTabV2]; 2]`、移行が必要な旧形式のみクローン）を追加し `session_matches` で使う。同じ借用形は指摘6の `keep_unknown_keys_of`（`settings.rs:625-633`、クロージャ内で両セッション分を再クローン）や `last_pinned_tabs`（`settings.rs:2651-2655`、片側だけ欲しいのに両側クローン）でも効く。
- 優先度: 高（毎フレームのホットパス＋直しが安い）

### 指摘2: 区切りドラッグ中、ratio 変更がセッション保存チェーンを毎フレーム発火させる

- 場所: `crates/app/src/workspace/panes.rs:356-358`（ドラッグで `drag_pane_gutter`）→ `panes.rs:176-185`（`self.ratio` 更新＋`cx.notify()`）→ `crates/app/src/workspace/session_save.rs:186-188`（`session_matches` が `migrated_ratio() == self.ratio` を比較）→ 変わっていれば `session_save.rs:211-222`（スナップショット構築＋`cx.defer` で `session::save_tabs`）→ `crates/app/src/session.rs:95-114`（全ウィンドウ分クローン）→ `crates/app/src/settings.rs:2194-2202`（`Settings` 全体をクローンして比較し、変われば `cx.notify()`）→ `crates/app/src/explorer.rs:1332`（全タブの Explorer が設定を observe）＋ `explorer.rs:1551-1552`（`on_settings_changed` が設定を再クローン）。
- 何が起きるか: 区切りは今や常時存在しドラッグ可能になったため、ドラッグ中の毎マウスムーブ／毎フレームで、(a) ワークスペース全体の再描画、(b) 全タブ分のセッション・スナップショット構築（パス複製）、(c) `Settings` 全体クローン＋設定ストア通知、それを受けた全タブの Explorer の設定再クローン（`explorer.rs:1551-1552`）とその末尾の `cx.notify()`（`explorer.rs:1648`）、が連動する。なおディスク書き込み自体は 500ms デバウンス（`settings.rs:22,2207-2225`）があるため、ここで問題なのはメモリ上のクローンと通知の連鎖であり、ファイルI/Oではない。ウィンドウ移動・リサイズには400msデバウンスの前例がある（`session_save.rs:227-248` のコメント「a drag does not notify every view on each frame」）が、ratio の経路にはそれがない。旧モデルでも分割タブの区切りドラッグでは同じ形だったが、常時表示になったことで常時踏めるようになった。
- 補足1（同じ連鎖の別入口）: `drag_pane_gutter` はクランプ後の ratio が前フレームと同一でも無条件に `cx.notify()` する（`panes.rs:176-185` に変化判定なし）。またタブ並べ替えドラッグでも、交換のたびに `move_tab_in` が通知し（`tabs.rs:1027-1030`）、次の描画で順序差分として同じ保存連鎖に入る。こちらは「1フレームに1交換」制限がある（`tabdrag.rs:132-135,263-265`）ため頻度は交換回数に限られる。
- 補足2（単発の入口）: ペインのフォーカス切替やタブ切替でも、`focused_pane`／アクティブ位置の差分で `session_matches` が外れ（`session_save.rs:169,186-188`）、同じ保存連鎖が切り替え1回につき1回走る。旧モデルでもタブ切替では同様だったが、ペイン間フォーカス移動（クリックで頻繁に起きる）が新しい入口として加わった。頻度は操作回数に限られるため、ドラッグ中の毎フレーム発火（本文）とは重みが違う。
- 影響の大きさ: 推定。ドラッグ中60fps ×（`Settings` クローン × (1＋T)回級＋スナップショット）。`Settings` の実サイズ次第だが、タブ数が多いほど通知連鎖が伸びる。描画自体の再構築（両ペインのリスト再描画）が支配的ではあるため、単独で致命的という評価にはしない。
- 直す難易度と直し方: 易〜中。区切りドラッグ終了時に ratio を保存する（`Splitter` の `on_end` は既に `panes.rs:359-363` にある）、または ratio 専用のデバウンス保存（`remember_bounds` と同型のタスク置換）に寄せる。ドラッグ中は `session_matches` の ratio 比較を止めるだけでもよい。
- 優先度: 高（常時操作するドラッグ中のみだが、固定すれば丸ごと消える）

### 指摘3: `shows` / `shows_at` が O(1) から O(T) 線形走査になった上に毎フレーム多用されている

- 場所: `crates/app/src/workspace/pages.rs:355-369`（`shows`/`shows_at`/`tab_of`）→ `crates/app/src/workspace.rs:828-836`（`locate_id` が両ペインのタブを線形走査）。base では `active_view().entity_id() == owner.view` の単一比較だった。
- 何が起きるか: 毎フレームの呼び出し側が多い。`pane_page` のカスケード×2ペイン（`panes.rs:251-270`、`panes.rs:257-269` で Settings→Recycle→Home→What's New→Welcome を順に試行）、`sync_panes` 内の `page_shown`（`panes.rs:127`→`pages.rs:345-351`、5つの `*_open`）、`sidebar_props` のフラグ（`sidebar.rs:970-974`）、`page_focus` 経由（`pages.rs:416-433`）で `sync_focus_to_keyboard`（`sidebar_keys.rs:281-299`、毎フレーム）や `keys_follow_content`（`tabs.rs:333-343`）。Home は `home_at`（`home_page.rs:122-127`）がホーム一覧 × `shows_at` で O(H·T) となり、しかも `render_home_page` 内で `home_at`（`:657`）と `home_focus`→`home_at`（`:666`）の二重呼び出しがある。さらに `session_matches` 内の `tab_has_home`（`home_page.rs:145-150`）と `tab_page`（`session_save.rs:34-48`）もタブごとに `tab_of`→走査するので、毎フレーム O(T·(H+2)·T) の逆引き走査になる（`session_save.rs:151-152`）。
- 影響の大きさ: 推定。整数ID比較の走査であり、T が小さい間は誤差範囲。T=30、H=数個では毎フレーム数千回の比較級で、無視はできないが支配的でもない。ただし無駄は明らかで、包括的には安い。
- 直す難易度と直し方: 易。`shows_at(owner, side)` は「そのペインのアクティブタブの view が owner の view」と同値なので、`panes[side].active_tab().view.entity_id() == owner.view` の O(1) 比較に置換できる（閉じたタブでは不一致で false になり意味も一致する）。同様に `tab_has_home`/`tab_page` はループ中のタブ自身と owner.view を直接比較すれば O(H+2)。この1点で本指摘の毎フレーム走査の大半が消える。
- 優先度: 中

### 指摘4: Home を両ペインで表示すると、同じフレームでお気に入り一覧が最大4回構築される

- 場所: `crates/app/src/workspace/home_page.rs:514-555`（`home_follow_navigation`、表示中 Home ごとに `sidebar_favorites` を呼ぶ `:546`）と `home_page.rs:560-575`（`home_sync_favorite_images` が再度 `sidebar_favorites` を呼ぶ `:570`）。実体は `crates/app/src/workspace/sidebar/favorites.rs:615-657`（`Vec<(PathBuf, String, Icon)>` を構築し、各お気に入りで名前をクローンし、場所リストを線形走査 `places.iter().find` する O(N·P)）。
- 何が起きるか: 既存の設計では「表示中の Home について毎フレーム2回」が元々あった（`home_follow_navigation` と `home_sync_favorite_images` の二重呼び出し）。新規では両ペインに Home を表示できるようになり、表示中は最大2個の Home が対象になるため、同一フレームで最大4回、まったく同じお気に入り一覧を再構築する（場所 `places` はタブごとに異なる `Arc` だが、通常は同一内容）。ついでに `home_sync_favorite_images` 側は `home_favorite_images`（`home_page.rs:577-607`）でキー用の `PathBuf` 複製と `media.want` 呼び出しも毎フレーム行う。
- 影響の大きさ: 推定。Home が1ペイン表示中のみでも既存の2回分が毎フレームかかる（`Vec`＋文字列×お気に入り数）。両ペイン表示では2倍。お気に入りが数十個なら確保は数十個/フレーム級で、描画よりは軽いが、無駄としては明確。
- 直す難易度と直し方: 易〜中。同一フレーム内で owner_view ごとに1回だけ構築して使い回す（例: 2つの同期を1つのループに統合し、計算済み favorites を `home_favorite_images` へ渡す）。`places` の `Arc` ポインタ同一性でキャッシュする手もある。
- 優先度: 中（Home 表示時のみ。常時ではない）

### 指摘5: 統合APIがフォーカスペインの状態を毎回二重に構築・二重に走査する

- 場所: `crates/app/src/workspace/requests.rs:206-237`（`api_input` が互換シム `tabs`＝フォーカスペインと `panes`＝両ペインを毎フレーム構築）→ `crates/app/src/api.rs:921-982`（`WindowKey::of`/`matches` がフォーカスペイン分を2回比較）→ `crates/app/src/api.rs:1136-1167`（`window_state` が `pane_state` をフォーカスペイン分について2回実行）→ `selection_of` は全エントリを走査する（`api.rs:1092-1097`）。
- 何が起きるか: 変更なしのフレームでも、フォーカスペインのタブ入力が2回分確保され、キーが2回比較される（いずれも参照と比較が中心で軽い）。問題は再構築時（選択や一覧バージョンが変わったとき。フォルダ読み込み中は頻繁）で、フォーカスペイン各タブの `selection_of` が2回走り、全エントリ走査＋選択path文字列化が二重になる。また結果としてフォーカスペイン分が `tabs` と `panes` の両方に複製されて保持される（`state` への要求時のコストも含むが、そちらは要求時のみ）。
- 影響の大きさ: 推定。再構築は一覧完了や選択変更のたびに起き、その都度 フォーカスタブ数 × エントリ数 の走査が二重化する。大規模フォルダ＋選択ありで効く。変更なしフレーム側は軽微。
- 直す難易度と直し方: 中。各ペイン分を1回だけ構築して共有する（`Arc<PaneState>` 化、またはシムを `panes[focused]` から合成する）。保管側の分離だけでも、走査の二重化は解消できる。
- 優先度: 中

### 指摘6: `pane_groups()` の所有クローンAPIによる波及（セッション変更時・起動時）

- 場所: `crates/app/src/settings.rs:622-644`（`SessionWindow::keep_unknown_keys_of` 内の `shares_a_tab` が候補ごとに両セッションの `pane_groups()` をクローンし、最大で W×W_saved 回の全セッション複製）、`settings.rs:2647-2678`（`last_pinned_tabs` が側ごとに両グループをクローンして片方を捨て、さらに再クローン）。
- 何が起きるか: 効果的なセッション変更（タブの開閉・移動）のたびに UI スレッドで起きる経路（`session.rs:109` 経由）。タブ数とウィンドウ数の積で増える。起動時の `last_pinned_tabs` は1回だけなので影響は小さい。同型の所有クローンAPIは保存済みワークスペース側にもあり（`saved_workspaces.rs:58-68`）、件数だけ数えるような呼び出し（`sidebar/menu.rs:1308`、`saved.rs:854-856` のパネル行描画）でも全タブ分を複製してしまう。こちらはメニュー／パネル表示時のみで影響は小さい。
- 影響の大きさ: 推定。変更時のみ。大きなセッション（タブ多数×ウィンドウ多数）で顕在化する。
- 直す難易度と直し方: 易。指摘1と同じ借用アクセサで解消する。
- 優先度: 中（変更時のみ）／低（起動時側）

### 指摘7: 両ペイン常時描画とウィンドウ全体の再描画スコープ（設計コストの確認）

- 場所: `crates/app/src/workspace/panes.rs:219-245`（`render_pane_area` が両カラム＋区切り＋共有プレビューを無条件構築）、`panes.rs:292-325`（`pane_column`）、`crates/app/src/workspace/render.rs:24-99`（`Workspace::render` 内の同期群）、`crates/app/src/workspace.rs:874`（タブごとの Explorer を observe し、通知をワークスペース全体の `cx.notify()` に変換）。
- 何が起きるか: (a) 非分割だった旧モデルでは1つの Explorer しか描かれなかったのが、常時2ペイン描かれる（一覧は `uniform_list` で画面内行のみ描画されるため、増分は「もう1ペイン分の画面内行」であり、全行ではない）。(b) 任意タブの Explorer の通知（フォルダ監視イベント、メディア読込完了など）がワークスペース全体の再描画を引き起こし、そのたびに両ペイン分の同期処理（`sync_panes` `panes.rs:147-169` でのパス複製最大4個/フレーム、`sidebar_props` の全タブ行再構築、API入力、全タブの `session_matches`）が走る。通知の伝播経路は、タブ生成時に全タブへ張られる `cx.observe(&view, … cx.notify())`（`workspace.rs:874`）で、メディアストアの observe（`explorer.rs:1331`）等を受ける非アクティブタブからの通知もここに入る。(b) の構造自体は既存だが、常時2ペイン化により「常時可視な監視対象」が常に2つになる点は新規の増幅である。(c) タブストリップは2本分が毎フレーム構築され（`render.rs:537-571`）、タブごとの要素構築には文字列確保が伴う（`sidebar/tabs.rs:467-468,575` の `format!`／`titles.clone()`／`full_title()`）。タブ要素の総数は旧来の1本ストリップとほぼ同じだが、ストリップ単位の固定費（スクロール監視、ラベル等）と、`shown_workspace_name` の走査（`saved.rs:559-575`、ストリップの a11y ラベル経由でペインごとに加え `sidebar_props` 内でも1回）が二重になる。
- 影響の大きさ: 推定。(a) は設計上の必然コストとして受け入れるしかない。(b) はアニメーション中（タブの滑走、ドラッグ中の位置通知、メディア画像の到着連続など）にはフレーム単価が高いが、静止時は通知が途切れるため実害は限定的。
- 直す難易度と直し方: (a) は不可（モデル変更）。(b) は中〜難（通知のスコープ分割は GPUI のエンティティ粒度の見直しを伴う）。ただし指摘1・3・5が直れば (b) の単価は大きく下がる。
- 優先度: 低（設計コスト。監視項目として記載）

### 指摘8: 復元は全タブを即時に生成し、新規ウィンドウは同一フォルダの Explorer を2つ作る

- 場所: `crates/app/src/workspace/restore.rs:133-191`（両ペインの全保存タブを `insert_tab`、各タブの Home/Settings/Recycle も即時構築 `:160-180`、空グループには相手側先頭フォルダのタブを補完 `:182-188`）、`crates/app/src/workspace.rs:738-745`（セッションなしの新規ウィンドウで右ペインに同一フォルダのタブを作成）、`crates/app/src/workspace.rs:865-875`（`make_tab` で Explorer 新規生成＋イベント購読＋observe）、`crates/app/src/explorer.rs:1497`（生成直後に `navigate`＝一覧取得開始）、`explorer.rs:1540-1546`（Explorer ごとに `"places"` スレッドを起動）、`explorer.rs:1318-1357`（生成ごとにイベントループ・購読群・プレビューエンティティ・テキスト入力2つ）。
- 何が起きるか: 起動・セッション復元では、タブ数ぶんの Explorer 生成、一覧取得、監視開始、places取得スレッドが一斉に始まる。遅延（最初にアクティブになるまで一覧を始めない）方式は存在しない。加えて新規ウィンドウでは同一フォルダの一覧取得が2回走る。なおフォルダ一覧自体はバックグラウンド取得で UI スレッドを塞がない（下記「問題なし」参照）ため、コストは生成・スレッド・監視の立ち上げに集中する。他ウィンドウの復元はターンごとにずらしてある（`crates/app/src/app_windows.rs:35-58`）点は良い。
- 影響の大きさ: 推定。タブ数×ウィンドウ数に比例。タブが十数個なら体感しにくいが、「places スレッド×タブ数」は無駄として明確（内容は共有のはずのエンティティ生成時に逐タブ取得）。同一フォルダの二重一覧は新規ウィンドウ起動ごとに必ず発生する。
- 直す難易度と直し方: 難（遅延一覧化は履歴・ページ・同期の前提に触れる）。現実的には「右ペインの初期タブは既存タブの places/model を共有する」等の部分最適化が考えられるが、深追いは推奨しない。
- 優先度: 低〜中（タブ数が多い／遅いネットワークフォルダが多い場合に効く）

## 問題なしと確認できた点

- 非アクティブタブ・非表示ページは描画されない: `pane_column` はアクティブタブの Explorer（`panes.rs:293-295`、Entity ハンドルのクローンは安い）か、そのペインのページだけを挿入する。両ペインで別ページを同時表示できる一方、同一ペイン内の非アクティブタブの内容は描かれない。背景の Home も同期対象からは除外される（`home_page.rs:537-543` の `shows` フィルタ）。
- ページへの幅通知はガード付き: `set_available_width` は5ページ種すべてで値が変わったときだけ `cx.notify()` する（`home.rs:703-708`、`settings_panel.rs:966-972`、`recycle_bin.rs:584-590`、`welcome.rs:202-207`、`whats_new_page.rs:454-459`）。定常フレームの追加コストは1回の比較のみ。幅が変わるドラッグ中は毎フレーム通知されるが、これは再フィットに必要な振る舞いである。
- `set_pane_info` は同値なら早期リターンし通知しない（`explorer/preview.rs:913-916`）。`sync_panes` の毎フレーム更新は実質「比較のみ」で済む（パス複製の問題は指摘7に含めた）。
- `sync_locks` は全タブを走査するが、ロック状態が変わったタブだけを更新・通知する（`tabs.rs:801-813`）。定常時は読み取りのみで安い。
- セッションのディスク書き込みはデバウンスされる: 500ms（`settings.rs:22`）のタスク置換により連続変更は1回の書き込みにまとまり、序列化はバックグラウンドスレッドで行われる（`settings.rs:2207-2225`）。ウィンドウ位置も400msデバウンス（`session_save.rs:227-248`）。
- 統合APIの値なしフレームは比較のみ: `publish` はキーの `matches` が一致すれば状態を再構築しない（`api.rs:1115-1133`）。問題は再構築時の二重化のみ（指摘5）。
- 同期閲覧・フォルダ比較・共有プレビュー・ピアコピーは、オフ時は実質コストなし／軽微:
  - 同期閲覧オフ時: `pane_navigated` が早期リターン（`saved.rs:136-141`）。オン時の相手側フォルダ探索は別スレッド（`saved.rs:154-172`）。定常コストは `PaneInfo.synced` ブールのみ。
  - フォルダ比較オフ時: `refresh_compare` が即リターン（`saved.rs:202-205`）。オン時は生成・バージョンが変わったときだけバックグラウンドで比較し、`seen` で再実行を防ぐ（`saved.rs:223-248`）。毎フレームの `Arc` クローン2回は無視できる。
  - 共有プレビュー: 前提条件（設定有効・非カラムビュー・フォーカスペインにページなし）が揃ったときだけ幅計算（`panes.rs:125-145`。`fit_input` の入力構築を含む列幅の算術のみ）が走り、プレビュー画像の読み込みはホスト側のみ。旧モデルでは分割時のみだった計算が常時ペイン化で前提に含まれるようになった点は軽微な増分として指摘7に含めた。
  - ピア（相手ペイン）コピー/移動: 定常コストは `PaneInfo.peer` の `PathBuf`（指摘7）。実コピーはコマンド実行時のみ（`explorer/ops.rs:1693-1722`）で、今回の差分に新規の常駐コストは見当たらない。peer が事実上常に `Some` になり関連コマンドが常時有効になった点は挙動変更であり、背景コストではない。
- タブドラッグ中の横ペイン間ライブ再順は抑止されている: `on_tab_drag_move` は開始ペイン以外へのライブ交換を行わず（`tabdrag.rs:254-265`）、ドロップ時のみ移動する。マウスムーブごとの再順は「1フレームに1回」に制限される（`tabdrag.rs:263,132-135` の `moved`/`frame`）。交換時の通知（`tabs.rs:1030`）が指摘2の保存連鎖に入る点は指摘2の補足1参照。
- 非表示タブのサムネイル新規生成はない: サムネイル要求は描画時に可視範囲から出される（`explorer/view/list.rs:619-627` の `media_for`）で、要求はフレーム終了時に確定し（`media.rs:1931-1943` の `end_frame`）、描画を止めたビューは要求集合から外れる（`media.rs:1887-1907` の `want`）。非アクティブタブの購読（メディア／設定）自体は生きている（指摘7）が、その購読経由で新規の画像生成が走る経路は見つからなかった。
- タブストリップの細部（「＋」ボタン、ワークスペース名、レイアウトボタン）は左ペイン側のみ、滑走ハイライトもフォーカスペイン側のみ（`render.rs:623-625,722-731`）。オーバーフロー時の「All tabs」ボタン自体は描かれるが、全タブ分のメニュー項目はクリック時にのみ構築される（`title_bar.rs:252-255,261-276`）。
- 復元時のフォルダ一覧取得は同期読み込みではない: `Explorer::new` 末尾の `navigate`（`explorer.rs:1497`）は世代を発行して戻り、結果は DirService 経由で届く（`explorer/navigation.rs:74-76,208-216`）。復元の重さは生成とスレッド起動に寄る（指摘8）。
- ページの最小化フィッティング自体はスカラー計算のみで、再ソート・再フィルタの追加はない（各ページの `sizes()`/`column_w` 系。例 `home.rs:714-728`、`settings_panel.rs:974`）。

## 既存（pre-existing upstream）

以下は base `bed81cd` 時点から存在する構造であり、今回の差分は増幅・対象拡大に留まるものを既存として分けた。指摘本文で「新規」としたもの（`pane_groups()` クローン、`shows_at` の走査化、両ペイン常時描画、区切りドラッグの常時化）以外はここに属する。

- `sidebar_props` の毎フレーム全タブ行再構築: `render.rs:96-97` → `sidebar.rs:927-980`。タブごとに `page_title`（ページ名の文字列化含む）、`tab_title()`、`tip_of` のパス文字列化（`sidebar.rs:903-917`）、`tab_drop_folder` の `PathBuf` 複製（`tabdrag.rs:365-372`）が走り、行全体の等価比較で確定する。旧版も同じ毎フレーム構築であり、新版の1行あたりの処理はむしろ軽い（分割タブの結合文字列化が消えた）。対象タブ総数も本質的には同じ。
- `sync_history_pages` の毎フレーム全タブ走査: `render.rs:72` → `pages.rs:295-317`。`all_views()`（`workspace.rs:782-787`、Entity ハンドル収集で安い）＋タブごとの `page()` 読み取り。旧版も同じ走査だった。
- セッション変更時のクローン連鎖（スナップショット構築、`snapshot.clone()`、`session.rs` の全ウィンドウ複製、`SettingsStore::update` の全体クローン）: `session_save.rs:62-93,211-222`、`session.rs:91-115`、`settings.rs:2194-2199`。ファイル書込みのデバウンスは既存。今回の新規増幅は指摘1・2・6の側。
- 非アクティブタブの Explorer が監視・購読・タイマーを保持し続ける構造: Explorer 生成（`explorer.rs:1329-1357` の購読群、`explorer.rs:1502-1549` のサービスとイベントループ、`explorer.rs:1497` の一覧開始、`explorer/navigation.rs:208-216` の `watch: true`）は既存のモデルであり、今回の差分で可視性（アクティブかどうか）によるゲートは追加されていない（ただし Explorer 自体の差分はごく小さい）。スケールは「タブ数に比例して常駐」であり、両ペイン化でタブ総数の内訳が変わる以上の増幅はない。例外的に、サムネイルの新規生成要求は描画駆動のため非表示タブからは出ない（「問題なし」参照）。タイマー類も常駐ポーリングではなく、読み込み表示の遅延1回（`explorer/navigation.rs:247-259`）や、保留中のクラウド読み取りがある間だけのポーリング（`explorer/cloud.rs:607-617`）である。なおサイドバー側は現在ビューのみを observe する作りになっており（`sidebar.rs:652-664` の `set_props`／`view_watch`）、タブ側の全件 observe（`workspace.rs:874`）とは対照的である。
- ワークスペースを開く操作での O(T×S) 級走査（置換済み判定、ピン重複判定など、旧 `saved.rs` 相当箇所）や、タブ移動・ピン付け時の走査: ユーザー操作1回限りのコスト。

## 修正結果（指摘1〜3、2026-12-16）

指摘4〜8には手を入れていない。概要は `PANE-TABS-PROGRESS.md` の「Perf fixes 1–3」節も参照。

- 指摘1: 修正済み。借用アクセサ `Session::pane_groups_ref()`（`settings.rs`、`PaneGroupsRef`＝v2 は自セッションの `&[SessionTabV2]` スライス、pre-v2 のみ移行済みグループを所有）を追加し、`session_matches`（`session_save.rs`）はそれで歩くため、毎フレームの変更なし判定は全タブをクローンしない。ブリーフが任意とした指摘6側の2呼び出し（`keep_unknown_keys_of`、`last_pinned_tabs`）も同形に移行した（後者は全タブのクローン自体を廃止）。復元系の所有形 `pane_groups()` はそのまま。
- 指摘2: 修正済み。画面上の ratio は従来どおり即時更新されるが、`session_matches` は区切りドラッグ中（`dividers.panes`）に ratio 比較を行わず、ドラッグ中の毎マウスムーブでのスナップショット構築・Settings クローン・全タブへの通知の連鎖を止めた。最終値はドラッグ終了時に保存される（`Splitter` の `on_end` がフラグを落として通知し、次のフレームの比較で不一致となり1回だけ保存する。ドラッグ中の正当な不一致に対する debug_assert の適用除外もこの範囲に含む）。`drag_pane_gutter` にも変化なしガードを追加（クランプ後 ratio が同一なら notify しない）。ドラッグ中のウィンドウ終了時は、クローズ時の最終保存経路が存在しないため最後に保存されたセッションが残り、ドラッグ前の ratio に戻る（過渡値が保存されることはない）。
- 指摘3: 修正済み。`shows`/`shows_at` は「そのペインのアクティブタブの view が owner の view」の O(1) 比較に置換（閉じたタブでは不一致＝false で従来どおり）。`tab_has_home` と `tab_page` も `tab_of` による逆引きをやめ、対象タブ自身と `owner.view` を直接比較する形にした。

検証: `cargo check -p arke-app --tests` / `cargo build -p arke-app` 成功。全 lib スイート（cargo-nextest）1662件実行で1661 passed・565 skipped、1件が既知の遅い `sort_flyout_by_keyboard`（`tests::keyboard_reach`）のタイムアウト（単体では約58秒で通過、「changed_settings」側は全体実行内でも通過）。`settings_about_shows_it_and_turns_it_off` は nextest では通過。新規テスト2件（`pane_groups_ref_matches_pane_groups`、`the_pane_ratio_is_saved_when_the_divider_drag_ends`）を追加。GUI確認も実施済み（当ホストの gui-vnc-umi コンテナ、xdotool操作）: 区切りドラッグで画面上の位置は即時移動し、リリース後に保存された ratio が画面レイアウトと一致すること、再起動後にドラッグ位置へ復元されること、左ペインに Home を表示したまま右ペインが操作可能であることを確認（スクリーンショット `arke-perf-fix-*.png` を Samba 共有に配置）。

## 修正結果（指摘4〜5、2026-12-16）

指摘6〜8には手を入れていない。概要は `PANE-TABS-PROGRESS.md` の「Perf fixes 4–5」節参照。

- 指摘4: 修正済み。描画時の `home_follow_navigation` と `home_sync_favorite_images` の2ループを1つの `home_sync`（`home_page.rs:530`、描画時は `home_paint_sync` 経由で `render.rs:70` から、履歴ステップ時は従来どおり `home_follow_navigation` から）に統合し、表示中の Home ごとに `sidebar_favorites` を1回だけ構築（各 Home の所有タブの `places` から。`places` の `Arc` はタブごとに異なりうるため owner_view 単位で構築）して、場所・お気に入りの同期とお気に入りアイコンの同期の両方に共用するようにした。従来は両ペイン表示時に同一フレームで最大4回構築していた。表示内容・順序・クリック時の挙動は不変。検証: `cargo check -p arke-app --tests` 成功、`tests_home_favorites` 8 passed（3 ignored）。
- 指摘5: 修正済み。`api_input`（`requests.rs:207`）は両ペイン分だけを供給するようになり（互換シム用の入力 `TabInput`/`WindowInput.tabs` は廃止）、`WindowKey`（`api.rs:911`）も各ペインを1回だけキー化・比較する（フォーカスペインのキーがシム分を兼ねる）。`window_state`（`api.rs:1119`）は各ペインの `PaneState` を選択走査込みで1回だけ構築して `Arc<PaneState>` 化し（`TabState.panes`／`PaneGroupState.tabs`、`api.rs:772`）、互換シム `tabs` は `panes[focused]` からその `Arc` を共用して合成する。フォーカスペインの二重走査も二重保管もなくなった。`state` の JSON（`tabs` シム含む）は従来と同一（値も `active` の付き方も不変）。検証: `cargo check -p arke-app --tests`／`cargo build -p arke-app` 成功、`integration_api` 緑（`state_lists_the_focused_panes_tabs` を拡張し、シムのペイン内容が `panes[focused]` の各タブと一致することと `Arc` 共用を assert）。GUI確認は時間切れのため未実施（ブリーフの指示どおり最終報告で明記）。
