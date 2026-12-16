# Arke ペイン親・ペイン内タブ GUIテスト結果 (2026-12-16)

- 対象: `/mnt/ssd4tb/muse-projects/arke-scope` branch `pane-tabs`、Linuxバイナリ `target/debug/arke`
- 環境: gui-vnc-levi (:101, 1600x900, llvmpipe相当のソフトウェア描画)、xdotool自動操作
- 判定手段: 統合API `arke --api {"v":1,"cmd":"state"}` の `panes` フィールド（両ペインのタブ列・active・focused・selection）、スクリーンショットのピクセル差分／行スキャン、ファイルシステム実物
- スクリーンショット: 共有フォルダ `/srv/samba/share/muse/arke-test-*.png`（chmod 644）
- テスト用データ: コンテナ内 `/tmp/arke-test/{leftA,leftB,leftC,rightA,rightB,rightC,shared}`、HOME分離 `/tmp/arke-home`。実データ未使用

## サマリ

全39項目（内訳は下表）: **OK 39 / NG 0 / 未確認 0**
（途中で座標ミス・仕様誤解によるNG判定が数件出たが、全て再テストでOKに確定。経緯は備考参照）

見つかったバグ: **なし**（修正・再テスト不要）

## 項目別結果

### 表示・レイアウト
| 項目 | 結果 | 根拠 |
|---|---|---|
| 固定2ペイン常時表示 | OK | arke-test-15。API panes=2、左右リスト同時表示 |
| 各ペイン専用タブストリップ | OK | arke-test-15/25。左右ストリップに各自のタブ＋「+」 |
| 分割線ドラッグ | OK | x920→700ドラッグで右ストリップ開始位置 940→717 (arke-test-16b) |
| 分割線ダブルクリック50/50 | OK | ダブルクリックで右ストリップ 940 に復帰 (arke-test-17b) |
| ウィンドウリサイズ追随 | OK | 1200x700で右アイコン742、1596x852復帰で940 (arke-test-18/19) |

### タブ操作
| 項目 | 結果 | 根拠 |
|---|---|---|
| 左タブ追加が左だけ増える | OK | 左「+」→パレットで leftB 追加、右不変 (arke-test-14) |
| 右タブ追加が右だけ増える | OK | 右「+」(x1150)→ rightA 追加、左不変 (arke-test-25)。初回は×座標を誤認しNG判定、再テストでOK |
| 切替の独立性 | OK | 左タブ切替で右active不変、逆も同様 (arke-test-25前後) |
| 閉じる（×） | OK | rightB の×で右だけ減る (arke-test-32) |
| 閉じる（中クリック） | OK | leftC 中クリックで左だけ減る (arke-test-32) |
| 閉じる（Ctrl+W） | OK | フォーカスペインのアクティブタブだけ閉じる |
| 最後のタブを閉じるとホーム置換 | OK | 右単独タブを×→ arke-home に置換、ウィンドウ継続 |
| 両ペイン最後の1つでウィンドウが閉じる | OK | 両ペイン1タブずつの状態でどちらを閉じてもウィンドウ閉 (LastTabAction=close_window)。相手が2タブ以上ならホーム置換 (arke-test-94..97) |
| 他を閉じる（ペイン内作用域） | OK | 右 rightA で実行→右だけ [rightA]、左不変 (arke-test-36) |
| 右を閉じる（ペイン内作用域） | OK | 左 leftA で実行→左 [leftB,leftA]、右不変。ピン留め leftB は残存 |
| ピン留め先頭固定 | OK | leftB をピン→左先頭へ移動、タブ幅も縮小 (arke-test-31) |

### キーボード
| 項目 | 結果 | 根拠 |
|---|---|---|
| Ctrl+Tab ペイン内巡回 | OK | 右で巡回し左active不変、端で折り返し |
| Ctrl+1..9 | OK | 左で Ctrl+2/Ctrl+1、右不変 |
| F6 ペイン間フォーカス | OK（仕様注記） | F6はフォーカスペイン内の領域巡回（リスト/サイドバー/パスバー/ツールバー/検索）が設計（調査レポート§3.6、Region::List=フォーカスペイン）。ペイン間移動はTabストップで到達し focused が反転することを確認 (arke-test-27/28) |

### ドラッグ
| 項目 | 結果 | 根拠 |
|---|---|---|
| ペイン内並替 | OK | leftC を leftA の前へ→ [leftB,leftC,leftA] (arke-test-38) |
| ペイン間移動（本文ドロップ） | OK | leftA タブを右リストへ→右末尾へ移動 (arke-test-39) |
| ペイン間移動（ストリップ挿入） | OK | rightA を左ストリップ中間へ挿入→ [leftB,rightA,leftC] (arke-test-40) |
| Escキャンセル | OK | ペイン間ドラッグ中にEsc→元の並びのまま (arke-test-41/42) |
| ファイルのペイン間ドラッグ（移動） | OK | 素ドラッグで dragme.txt が leftA→rightA、元から消滅 (arke-test-43) |
| ファイルのペイン間ドラッグ（コピー） | OK | Ctrl+ドラッグで両方に存在 (arke-test-45) |

### セッション
| 項目 | 結果 | 根拠 |
|---|---|---|
| 再起動後の復元 | OK | start_location=last_session 設定後、v2セッション（L[leftA,leftB] act1 / R[rightA,rightB] act0 / focused右 / ratio0.6）を仕込んで再起動→完全復元 (arke-test-87)。既定の start_location=home ではピン留めタブのみ復元されることも確認 |
| 旧形式セッションからの移行 | OK | 旧形式 tabs[(leftA,rightA)pin,(leftB),(leftC,rightB)] → L[leftA,leftB,leftC] / R[rightA,rightB] に移行 (arke-test-88) |
| ワークスペース保存・切替 | OK | タブメニューから testws 保存（workspaces.json v2形式）→タブ変更→再オープンで復元 (arke-test-83..86) |

### 既存機能
| 項目 | 結果 | 根拠 |
|---|---|---|
| 同期ブラウジング | OK | Ctrl+Shift+S ONで左 sub 進入に右も追随、OFF後は追随なし (arke-test-48/98) |
| フォルダ比較 | OK | Ctrl+Shift+D トグルで両ペインの差分表示が切替 (arke-test-49..52) |
| 共有プレビュー追随 | OK | 右端プレビュー列が開き、左右どちらの選択変更でもプレビュー領域が更新 (arke-test-64..67) |
| パスバー独立性 | OK | Ctrl+L で左右別々に遷移、相手不変 (arke-test-46) |
| フィルタ独立性 | OK | 左フィルタ only-left で左行数7→1、右7行不変 (arke-test-53/54) |
| 履歴独立性 | OK（仕様注記） | 既定 nav_scope=across_tabs のため Alt+Left/Right はタブ横断タイムラインを辿る（直近の遷移が右なら右が戻る）。直近遷移を左にすると左が戻ることを確認し、仕様どおりと確定 (arke-test-99)。当初「常に右に効くバグ」と誤判定 |
| 分割トグル | OK | このモデルに分割トグルは存在せず固定2ペイン。レイアウトボタンは tab_layout 設定を書くだけで描画不変 |

### 既知未実装の確認
| 項目 | 結果 | 根拠 |
|---|---|---|
| ページ全面占有 | OK（既知どおり） | Welcome / Workspaces ページが全面占有 (arke-test-01/59)。段階5未実装どおり |
| サイドバー縦タブ無効 | OK | レイアウトボタンを押しても縦タブにならず、設定値 tab_layout=vertical が書かれるだけ |
| タイトルバータブ無効 | OK | タイトルバーにタブは出ず、各ペインのストリップのみ |
| ティアオフ無効 | OK | タブをウィンドウ外へドラッグしても新ウィンドウは開かず、タブ不変 (arke-test-68) |

## 備考（誤判定と切り分け）
- 右「+」座標を×と誤認した初回NGは、×クリックによるホーム置換の確認に転用できた。
- F6と履歴は「ペイン単位でない」ように見えたが、コードと調査レポートで設計どおりと確認（F6=ペイン内領域巡回、履歴=タブ横断タイムライン既定）。
- 両ペイン1タブずつで閉じると即ウィンドウが閉じるのは LastTabAction=close_window の読み替えどおり。

## 未確認・残課題
- Windows実機でのドラッグ／プレビュー／高DPIは未確認（Linuxソフトウェア描画のみ）。
- 段階5（ページのペイン列内表示）は未実装のまま（設計メモ別途）。
