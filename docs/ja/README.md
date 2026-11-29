# RJS ドキュメント（日本語）

**バージョン：Standalone 0.5.0**  
**プロジェクト：Referenced JSON Script**

> このドキュメントは、本リポジトリに含まれる独立した平文版ランタイムのみを説明します。VLG、Tauri、AES 復号には依存しません。VLG に残す暗号化リソース向け RJS 統合版は別プロジェクト／別統合として維持され、本ライブラリで置き換えるものではありません。

## 1. RJS とは

RJS は、JSON 形式の構造化データを主な出力対象とする軽量スクリプト言語です。`.rjs` ファイルにデータ、モジュールの import、型制約、小規模な計算ロジックを記述し、実行結果を JSON オブジェクトとして取得できます。

主な用途：

- ビジュアルノベル、ゲーム、アプリのキャラクター、章、アイテム、設定などの構造化データ。
- データを複数モジュールに分割し、公開された値を `import` で参照する。
- 通常の JSON 設定ファイルを読み込む。
- 関数、条件分岐、ループを使って JSON データを生成・整理する。
- Rust から RJS を読み込み、`serde_json::Value` または JSON 文字列を取得する。

RJS は汎用システムプログラミング言語でも JavaScript の代替でもありません。実行結果は JSON データであり、任意の Rust オブジェクトや実行可能プログラムではありません。

## 2. ビルドと実行

### 必要環境

- Rust Edition 2024 に対応する Rust ツールチェーン。
- VS Code 拡張機能の開発・パッケージ化には Node.js 18+ と npm。

### CLI のビルド

プロジェクトのルートで実行します。

```bash
cargo build --release
```

サンプルの実行：

```bash
cargo run -- examples/character-list.rjs
cargo run -- examples/character-list.rjs --pretty
```

実行ファイル名は `rjs` です。CLI の形式：

```text
rjs <entry.rjs> [--pretty]
```

CLI はエントリーファイルと import 先を読み込んで評価し、エントリーモジュールの `main` export を JSON として標準出力へ出力します。`--pretty` は整形出力を有効にします。エラーは標準エラーに出力され、失敗時は 0 以外の終了コードを返します。

## 3. RJS ファイルの構成

一般的なエントリー `.rjs` ファイルは次の要素で構成されます。

1. `import`：RJS モジュールまたは JSON ファイルを読み込む。
2. `type`：型を宣言する。
3. `func`：関数を宣言する。
4. トップレベル代入：モジュール内だけで使う private データを宣言する。
5. `export`：公開オブジェクトを宣言する。エントリーファイルには `main` が必要。

例：

```rjs
import { json as conf } from "./config.json"
import { items as itemData } from "./items.rjs"

type Character = {
  name: string,
  age: number,
  tags: string[]
}

func isAdult(age: number, region: string) {
  if (region == "JP") {
    return age >= 20
  } else {
    return age >= 18
  }
}

// export のないトップレベル代入はモジュール内限定です。
privateTitle = "Character List"

export main: { title: string, region: string, characters: Character[] } {
  title = privateTitle,
  region = conf.region,
  characters = itemData
}
```

すべての `export` の値はオブジェクトでなければなりません。また `parse_file()` のエントリーモジュールには、`main` という名前のオブジェクト export が必要です。

## 4. import とモジュール

### 4.1 RJS モジュールの import

```rjs
import { characterList } from "./characters.rjs"
import { characterList as characters } from "./characters.rjs"
```

読み込まれるモジュールは、対象の名前を `export` で明示的に公開する必要があります。`export` のないトップレベル値は定義元モジュール内でのみ参照でき、他のモジュールから import できません。

### 4.2 JSON の import

JSON ファイルの import 元シンボル名は `json` に固定されており、必ず alias を指定します。

```rjs
import { json as config } from "./config.json"

export main {
  region = config.region
}
```

JSON のシンボルを alias なしで import することはできません。また、`json` 以外の元シンボル名も指定できません。JSON ファイル全体が 1 つの `json` 値として読み込まれます。

### 4.3 パスの規則

- エントリーファイルのパスは絶対パス、またはプロセスのカレントディレクトリからの相対パスを指定できます。
- import パスは、その import を記述したファイルのディレクトリを基準に解決されます。ネストした import も同じ規則です。
- import には相対パスを指定してください。絶対パスの import は拒否されます。
- `..` で親ディレクトリや兄弟ディレクトリを参照できます。パスは正規化され、対象ファイルが確認されます。
- 対応する拡張子は `.rjs` と `.json` のみです。
- ファイルは UTF-8 の平文として読み込まれ、復号処理は行われません。
- RJS モジュールの循環 import は検出され、エラーになります。
- 各モジュールのすべての `import` は、最初の `export` より前に記述する必要があります。

## 5. 言語仕様

### 5.1 コメント

```rjs
// 1 行コメント
/* 複数行の
   コメント */
```

### 5.2 値

文字列、数値、真偽値、`null`、配列、オブジェクトなどの JSON 値を扱えます。

```rjs
name = "Murasame"
age = 20
active = true
note = null
labels = ["main", "event"]
profile = {
  name = "Murasame",
  age = 20
}
```

オブジェクトリテラルのフィールド代入には `=` を使います。オブジェクト型のフィールド型宣言には `:` を使います。文字列はダブルクォートで囲み、次のエスケープに対応します：`\\`、`\"`、`\n`、`\r`、`\t`、`\0`。

### 5.3 private データと public export

```rjs
internalConfig = { region = "JP" }

export metadata {
  version = "1.0"
}
```

`internalConfig` はこのモジュール内でのみ使用できます。`metadata` は公開値であり、他の RJS モジュールから import できます。export する値はオブジェクトである必要があります。

### 5.4 型宣言

```rjs
type Item = {
  name: string,
  count: number,
  unlocked: bool,
  description: string | null,
  tags: string[]
}

export main: { items: Item[] } {
  items = [
    { name = "Key", count = 1, unlocked = true, description = null, tags = ["quest"] }
  ]
}
```

組み込み型：

| 型 | 意味 |
|---|---|
| `string` | 文字列 |
| `number` | 数値 |
| `bool` | 真偽値 |
| `null` | null 値 |
| `array` | 要素型を限定しない配列 |
| `object` | オブジェクト |
| `any` | 任意の JSON 値 |

その他の型表記：

- `Item[]`：各要素が `Item` に一致する配列。
- `string[]`：文字列配列。
- `[]`：任意の値を含む配列。`any[]` と同じ意味。
- `string | null`：union 型。いずれかに一致すれば有効。
- `{ name: string, age: number }`：オブジェクト構造型。

型システムの制限：

- 独自型は参照される前に宣言する必要があります。前方型参照はできません。
- オブジェクト型で宣言したフィールドはすべて必須で、型も一致する必要があります。追加フィールドは許可されます。
- 型宣言はモジュール内限定であり、`import` によって型を公開することはできません。
- 実行時チェックの対象はトップレベルの private 値、export 値、関数引数です。関数内ローカル変数、後続のオブジェクト変更、関数戻り値に対する完全な静的型検査はありません。
- ジェネリクス、継承、interface、enum、optional field 構文、型推論は未対応です。

### 5.5 関数

```rjs
func isAdult(age: number, region: string) {
  if (region == "JP") {
    return age >= 20
  } else {
    return age >= 18
  }
}

export main {
  result = isAdult(20, "JP")
}
```

- `func name(...) { ... }` で関数を宣言します。
- 引数は位置引数です。引数の型注釈は省略できます。
- 固定引数は任意の個数を指定できます。
- 最後の引数を可変引数にできます。例：`func collect(first: number, ...rest: string) { ... }`。関数内では `rest` は配列です。
- `return` は現在の関数を直ちに終了します。式なしの `return` は `null` を返します。
- デフォルト引数、名前付き引数、戻り値型注釈、オーバーロード、再帰クロージャには対応していません。
- 現在の実行位置で参照可能な名前付き関数のみ呼び出せます。任意の式の戻り値を関数として呼び出すことはできません。
- 関数内からメンバー／インデックス代入を行うことで、アクセス可能な外部オブジェクトや配列を変更できます。関数内の通常の名前代入（例：`temp = []`）は関数ローカル変数を作成し、同名のグローバル変数を直接上書きしません。

### 5.6 if / else if / else

```rjs
func classify(score: number) {
  if (score >= 90) {
    return "A"
  } else if (score >= 60) {
    return "B"
  } else {
    return "C"
  }
}
```

- `if` は関数または即時実行 arrow ブロック内でのみ使用できます。
- 分岐チェーンには最後の `else` が必須です。
- `else if` に対応しています。
- `if` は式としても使用できますが、実行コンテキストと最終 `else` の制限は同じです。

### 5.7 for ループ

```rjs
func makeNumbers() {
  values = []
  for (i = 0, i < 5, i++) {
    values[i] = i
  }
  return values
}
```

構文：`for (変数 = 整数の初期値, 条件式, 変数++ または 変数--) { ... }`

- 関数または即時実行 arrow ブロック内でのみ使用できます。
- 更新対象の変数は初期化変数と同じでなければなりません。
- 更新は `i++` と `i--` のみ対応します。`i += 2` や任意のステップ式は使えません。
- 初期値は整数である必要があります。
- 1 ループあたり最大 1,000,000 回です。上限を超えるとエラーになります。
- `return` は関数を終了し、ループも中断します。

### 5.8 即時実行 arrow ブロック

```rjs
export main {
  total = (() => {
    temp = 10
    return temp + 5
  })
}
```

現在対応している形式は引数なしの `() => { ... }` のみです。式の評価時に直ちに実行され、ブロックの結果が式の値になります。保存、受け渡し、後から呼び出し可能な関数オブジェクトではありません。ブロック内の一時変数は実行終了時に破棄されます。

### 5.9 配列、オブジェクト、アクセス

```rjs
func build() {
  data = [{ name = "A" }, { name = "B" }]
  data[0].name = "Alpha"
  data[2] = { name = "C" }
  return data
}
```

対応する操作：

- 配列リテラル `[...]`。
- オブジェクトリテラル `{ key = value }`。
- メンバー参照 `object.field`。
- 配列インデックス参照 `array[index]`。
- オブジェクトフィールドと配列要素への代入。
- 配列、文字列、オブジェクトの `.len()`。

配列インデックスは 0 以上の整数である必要があります。範囲外の読み取りはエラーです。現在の長さを超えるインデックスに代入すると、中間要素は `null` で埋められます。

`.len()` は引数を取りません。配列要素数、文字列の Unicode 文字数、またはオブジェクトのフィールド数を返します。

### 5.10 演算子

| 分類 | 演算子 |
|---|---|
| 単項 | `!`、`-` |
| 算術 | `+`、`-`、`*`、`/`、`%` |
| 比較 | `>`、`<`、`>=`、`<=`、`==`、`!=` |
| 論理 | `&&`、`||` |

どちらかのオペランドが文字列の場合、`+` は文字列連結を行います。それ以外は数値加算です。論理演算子は短絡評価を行い、結果は bool です。偽として扱われる値は `null`、`false`、数値 `0`、空文字列、空配列、空オブジェクトです。それ以外は真として扱われます。

## 6. Rust ライブラリの利用

別の Rust プロジェクトの `Cargo.toml` にローカルパス依存を追加します。

```toml
[dependencies]
rjs = { path = "../RJS" }
```

将来 crates.io に公開した場合は、path 依存を公開バージョン指定に変更してください。

### 6.1 エントリーファイルを解析する

```rust
use rjs::parse_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = parse_file("./story/main.rjs")?;

    // main は serde_json::Value
    let main_value = document.main();
    println!("{main_value:#}");

    // エントリーモジュールの全公開 export
    for (name, value) in document.exports() {
        println!("{name}: {value}");
    }
    Ok(())
}
```

`parse_file(path)` は UTF-8 の平文 `.rjs` を読み込み、RJS / JSON import を解決して評価し、`Result<RjsDocument, String>` を返します。エントリーモジュールには `main` というオブジェクト export が必要です。

### 6.2 JSON 文字列を取得する

```rust
use rjs::parse_file_json;

let json = parse_file_json("./story/main.rjs")?;
```

これは `main` の compact JSON を返します。整形出力が必要な場合：

```rust
let document = rjs::parse_file("./story/main.rjs")?;
let pretty = document.main_json_pretty()?;
```

### 6.3 main を要求せずにモジュールを読み込む

```rust
use rjs::load_module;

let exports = load_module("./story/characters.rjs")?;
let characters = exports.get("characters");
```

`load_module()` は公開 export を `HashMap<String, serde_json::Value>` として返し、`main` の存在を要求しません。

### 6.4 メモリ上のソースを評価する

```rust
use rjs::parse_source;

let exports = parse_source(r#"
export main {
  title = "Hello RJS",
  version = 1
}
"#)?;
```

`parse_source()` には import resolver がありません。ソースに `import` が含まれる場合はエラーになります。

### 6.5 独自 import loader を渡す

```rust
use rjs::parse_source_with_loader;
use serde_json::json;
use std::collections::HashMap;

let source = r#"
import { json as settings } from "settings.json"
export main { region = settings.region }
"#;

let exports = parse_source_with_loader(source, |specifier| {
    if specifier == "settings.json" {
        Ok(HashMap::from([("json".to_string(), json!({"region": "JP"}))]))
    } else {
        Err(format!("unknown module: {specifier}"))
    }
})?;
```

コールバックにはソース内の import パス文字列が渡され、公開シンボルの map を返します。JSON import の場合、map に固定キー `json` を含める必要があります。ファイル読み込み、内容の解析、パスの扱いは呼び出し側の責任です。

### 6.6 公開 API 一覧

| API | 用途 |
|---|---|
| `parse_file(path)` | エントリー `.rjs` を解析・評価。`main` オブジェクトが必須 |
| `parse_file_json(path)` | エントリー `main` の compact JSON を返す |
| `load_module(path)` | モジュールの公開 export を読み込む。`main` は不要 |
| `parse_source(source)` | import なしのメモリ上ソースを評価 |
| `parse_source_with_loader(source, loader)` | 呼び出し側の loader で import を解決して評価 |
| `RjsDocument::main()` | `main` の `serde_json::Value` 参照を取得 |
| `RjsDocument::exports()` | エントリーモジュールの公開 export map を取得 |
| `RjsDocument::main_json()` | `main` を compact JSON にシリアライズ |
| `RjsDocument::main_json_pretty()` | `main` を整形 JSON にシリアライズ |

## 7. VS Code 対応

リポジトリの `vscode/` に拡張機能のソースがあります。現在の機能：

- `.rjs` ファイル認識とシンタックスハイライト。
- 軽量な構文診断。
- キーワードと現在のファイル内宣言の補完。
- Hover ヒント。
- ドキュメントシンボル／Outline。
- 静的スキャンによる定義ジャンプ。一部の import 定義にも対応。

チェックとパッケージ化：

```bash
cd vscode
npm install
npm run check
npx vsce package
```

重要な制限：現在の LSP 診断とシンボル解析は JavaScript で独立実装されており、Rust パーサーを直接呼び出していません。エディター補助機能であり、実行時検証と同じものではありません。複雑な構文や境界条件では Rust ランタイムと結果が異なる場合があります。最終的な判定は Rust ランタイムを基準にしてください。

## 8. できること／できないこと

### できること

- RJS ファイルを JSON データに解析する。
- 相対パスで RJS モジュールを分割・import する。
- 通常の JSON 設定ファイルを import する。
- モジュール内限定のトップレベル private 値を定義する。
- 公開オブジェクト値を export する。
- オブジェクト、union、配列型による実行時データ検証を行う。
- 名前付き関数、引数、可変引数、条件分岐、ループ、`return` でデータを計算する。
- Rust にランタイムを組み込む、または独立 CLI で実行する。

### 現バージョンでできないこと

- VLG 暗号化リソースの復号。本プロジェクトは UTF-8 の平文ファイルのみを読み込みます。
- VLG のリソース API、Tauri API、アプリケーションフレームワークとの統合。
- JavaScript、Rust、Shell、その他外部コードの実行。
- ネットワーク通信、データベースアクセス、システムコール、ファイル書き込み、任意の I/O。言語ランタイムにそのような組み込み機能はありません。
- async、スレッド、コルーチン、イベントループ、タイマー。
- 関数を通常の値として保存・受け渡し・動的呼び出しすること。`()` arrow ブロックは即時実行式です。
- 引数付き arrow 関数、デフォルト／名前付き引数、戻り値型注釈、関数オーバーロード。
- class、継承、interface、ジェネリクス、enum、例外捕捉、循環モジュール依存。
- `while`、`break`、`continue`、任意ステップのループ、ループ制御キーワード。
- 関数ローカル変数、戻り値、実行中の変更に対する完全な静的型検査。
- モジュール間での型宣言 import。import できるのは実行時の公開値のみ。
- 絶対パス import。対応する import は `.rjs` と `.json` のみ。

## 9. エラーと利用上の注意

公開解析 API はすべて `Result<..., String>` を返します。主なエラー：ファイルが存在しない／読めない、UTF-8 または JSON が不正、import パス解決失敗、未対応拡張子、循環 import、未知の名前、前方参照、未知の関数、引数個数不一致、未知／前方型参照、型不一致、最後の `else` がない、ループ初期値が不正、反復上限超過、`main` export がない／オブジェクトではない、などです。

ディレクトリ構成を整理し、実際のエントリーファイルからテストすることを推奨します。エディター診断は Rust ランタイムの検証の代わりにはなりません。

## 10. VLG 暗号化版との関係

RJS Standalone と VLG に残す暗号化リソース向け RJS 統合版は、別々の対象です。

- Standalone：平文ファイル、標準ファイルシステム、独立 Rust crate と CLI。
- VLG 統合版：暗号化リソース用に、VLG の既存リソース読み込み・復号フローを維持。

VLG の復号対応読み込み処理を Standalone の `parse_file()` に置き換えないでください。暗号化リソースのバイト列を UTF-8 の平文として扱うことになり、正常に解析できません。
