# RJS 使用文档（简体中文）

**版本：Standalone 0.5.0**  
**项目：Referenced JSON Script**

> 本文档只描述本仓库中的 RJS Standalone。它是独立的明文脚本语言运行库，不依赖 VLG、Tauri 或 AES 解密。VLG 中原有的加密资源版 RJS 是另一个独立维护的集成，不会被本项目替换。

## 1. RJS 是什么

RJS 是一种以 JSON 数据结构为主要输出目标的轻量脚本语言。它允许你把静态数据、模块导入、类型约束和少量计算逻辑放在 `.rjs` 文件中，运行时执行后生成 JSON 对象。

适合的用途：

- 视觉小说、游戏或应用中的角色、章节、物品、配置等结构化数据。
- 将大型数据拆分成多个模块，并通过 `import` 引用公开数据。
- 从普通 JSON 配置文件读取参数。
- 使用函数、条件和循环生成或整理 JSON 数据。
- 在 Rust 程序中加载 RJS，并取得 `serde_json::Value` 或 JSON 字符串。

RJS 不是通用系统编程语言，也不是 JavaScript 的替代品。它的执行结果是 JSON 数据，而不是任意 Rust 对象或可执行程序。

## 2. 安装与运行

### 2.1 环境要求

- Rust 工具链：支持 Rust Edition 2024。
- VS Code 扩展开发/打包：Node.js 18+ 与 npm。

### 2.2 构建 CLI

在项目根目录运行：

```bash
cargo build --release
```

运行示例：

```bash
cargo run -- examples/character-list.rjs
cargo run -- examples/character-list.rjs --pretty
```

编译后的可执行文件名为 `rjs`。CLI 用法：

```text
rjs <entry.rjs> [--pretty]
```

CLI 会读取入口文件，执行它及其导入模块，并将入口模块的 `main` 导出序列化为 JSON 输出到标准输出。`--pretty` 启用缩进格式。错误信息写入标准错误，失败时返回非零退出码。

## 3. RJS 文件结构

一个可作为入口运行的 `.rjs` 文件通常包含：

1. `import`：导入其他 RJS 模块或 JSON 文件。
2. `type`：声明类型。
3. `func`：声明函数。
4. 顶层赋值：声明当前模块私有数据。
5. `export`：声明模块公开对象；入口文件必须导出 `main`。

示例：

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

// 未使用 export 的顶层赋值是模块私有数据。
privateTitle = "Character List"

export main: { title: string, region: string, characters: Character[] } {
  title = privateTitle,
  region = conf.region,
  characters = itemData
}
```

注意：每个 `export` 的值都必须是对象。`parse_file()` 还要求入口文件公开导出名为 `main` 的对象。

## 4. 导入与模块

### 4.1 导入 RJS 模块

```rjs
import { characterList } from "./characters.rjs"
import { characterList as characters } from "./characters.rjs"
```

被导入模块必须通过 `export` 公开对应名称。未写 `export` 的顶层变量只在定义它的模块内部可见，不能从其他模块导入。

### 4.2 导入 JSON

JSON 文件的固定导入符号名是 `json`，必须使用别名：

```rjs
import { json as config } from "./config.json"

export main {
  region = config.region
}
```

不能把 JSON 默认符号直接命名为 `json`，也不能使用其他源符号名导入 JSON。一个 JSON 文件作为一个 `json` 值导入。

### 4.3 路径规则

- 入口文件路径可以是绝对路径，也可以是相对于进程当前工作目录的路径。
- 导入路径相对于**写出该 import 的文件所在目录**解析，嵌套导入也遵循此规则。
- 导入说明符必须是相对路径；绝对导入路径会被拒绝。
- `..` 可用于访问父目录或同级目录；路径会先规范化并检查目标文件。
- 当前支持 `.rjs` 和 `.json` 扩展名。
- 文件按 UTF-8 明文读取，不会执行解密。
- 检测到循环 RJS 导入时会报错。
- 所有 `import` 必须出现在当前模块第一个 `export` 之前。

## 5. 语言语法

### 5.1 注释

```rjs
// 单行注释
/* 多行
   注释 */
```

### 5.2 基本值

支持 JSON 值：字符串、数字、布尔值、`null`、数组和对象。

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

对象字面量使用 `=` 为字段赋值；类型对象使用 `:` 声明字段类型。字符串使用双引号。支持转义：`\\`、`\"`、`\n`、`\r`、`\t`、`\0`。

### 5.3 顶层私有数据与公开导出

```rjs
internalConfig = { region = "JP" }

export metadata {
  version = "1.0"
}
```

`internalConfig` 是模块私有值，只能在当前模块内使用。`metadata` 是公开导出，可以被其他 RJS 模块导入。公开导出必须是对象。

### 5.4 类型声明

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

内置类型：

| 类型 | 含义 |
|---|---|
| `string` | 字符串 |
| `number` | 数字 |
| `bool` | 布尔值 |
| `null` | 空值 |
| `array` | 任意元素数组 |
| `object` | 对象 |
| `any` | 任意 JSON 值 |

其他类型写法：

- `Item[]`：元素必须符合 `Item`。
- `string[]`：字符串数组。
- `[]`：任意元素数组，等价于 `any[]`。
- `string | null`：联合类型，符合其中任意一种即可。
- `{ name: string, age: number }`：对象结构类型。

类型限制：

- 自定义类型必须先声明，后续类型才能引用它；不支持前向类型引用。
- 对象类型中声明的字段都必须存在且类型匹配；额外字段允许存在。
- 类型声明只用于当前模块，不会通过 `import` 导出类型。
- 当前运行时会检查顶层私有值、公开导出值和函数参数；不会对函数局部变量、对象后续修改或函数返回值做完整静态类型检查。
- 不支持泛型、继承、接口、枚举、可选字段语法或类型推导系统。

### 5.5 函数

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

- 函数通过 `func name(...) { ... }` 声明。
- 参数按位置传递；参数类型标注可选。
- 支持任意数量的固定参数。
- 支持最后一个参数为可变参数，例如 `func collect(first: number, ...rest: string) { ... }`。函数体内 `rest` 是数组。
- `return` 立即结束当前函数并返回值；不写表达式时返回 `null`。
- 当前不支持默认参数、命名参数、函数返回类型标注、函数重载或递归闭包。
- 只能调用已在当前执行位置可见的具名函数；不能调用任意表达式返回的函数。
- 函数内对已有对象字段或数组元素赋值，可以修改可访问的外部数据；函数内使用普通名称赋值（如 `temp = []`）会创建当前函数局部变量，不会直接覆盖同名全局变量。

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

- `if` 只能在函数或立即执行箭头块内部使用。
- 每条分支链必须以最终 `else` 结束。
- 支持 `else if`。
- `if` 也可以作为表达式使用，但同样必须位于函数执行上下文内并带最终 `else`。

### 5.7 for 循环

```rjs
func makeNumbers() {
  values = []
  for (i = 0, i < 5, i++) {
    values[i] = i
  }
  return values
}
```

语法为：`for (变量 = 整数初值, 条件表达式, 变量++ 或 变量--) { ... }`

- 只能在函数或立即执行箭头块内部使用。
- 更新变量必须与初始化变量相同。
- 更新目前只支持 `i++` 和 `i--`，不支持 `i += 2` 或任意步长表达式。
- 初始值必须是整数。
- 单个循环最多执行 1,000,000 次，超过限制会报错。
- `return` 会直接退出当前函数并终止循环。

### 5.8 立即执行箭头块

```rjs
export main {
  total = (() => {
    temp = 10
    return temp + 5
  })
}
```

当前只支持无参数形式 `() => { ... }`。它会在表达式求值时立即执行，并把执行结果作为表达式值；它不是可保存、传递或稍后调用的函数对象。块内临时变量在执行结束后销毁。

### 5.9 数组、对象与访问

```rjs
func build() {
  data = [{ name = "A" }, { name = "B" }]
  data[0].name = "Alpha"
  data[2] = { name = "C" }
  return data
}
```

支持：

- 数组字面量 `[...]`。
- 对象字面量 `{ key = value }`。
- 成员读取 `object.field`。
- 数组读取 `array[index]`。
- 对象字段和数组索引赋值。
- 数组/字符串/对象的 `.len()`。

数组索引必须是非负整数。读取越界索引会报错；对数组赋值时，如果索引超过当前长度，会用 `null` 填充中间位置。

`.len()` 不接受参数，分别返回数组元素数、字符串 Unicode 字符数或对象字段数。

### 5.10 运算符

| 类别 | 运算符 |
|---|---|
| 一元 | `!`、`-` |
| 算术 | `+`、`-`、`*`、`/`、`%` |
| 比较 | `>`、`<`、`>=`、`<=`、`==`、`!=` |
| 逻辑 | `&&`、`||` |

`+` 在任一操作数为字符串时执行字符串拼接，否则执行数值加法。逻辑运算采用短路求值，并返回布尔值。条件判断的假值包括 `null`、`false`、数值 `0`、空字符串、空数组和空对象；其他值为真。

## 6. Rust 库调用

在其他 Rust 项目的 `Cargo.toml` 中添加本地路径依赖：

```toml
[dependencies]
rjs = { path = "../RJS" }
```

如果以后发布到 crates.io，可改用对应版本号依赖。

### 6.1 解析入口文件

```rust
use rjs::parse_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = parse_file("./story/main.rjs")?;

    // main 是 serde_json::Value
    let main_value = document.main();
    println!("{main_value:#}");

    // 获取入口模块的所有公开导出
    for (name, value) in document.exports() {
        println!("{name}: {value}");
    }
    Ok(())
}
```

`parse_file(path)`：

- 读取普通 UTF-8 `.rjs` 文件。
- 自动解析并执行 RJS / JSON 导入。
- 返回 `Result<RjsDocument, String>`。
- 要求入口模块导出对象 `main`。

### 6.2 获取 JSON 字符串

```rust
use rjs::parse_file_json;

let json = parse_file_json("./story/main.rjs")?;
```

该函数返回 `main` 的紧凑 JSON 字符串。若需要缩进格式：

```rust
let document = rjs::parse_file("./story/main.rjs")?;
let pretty = document.main_json_pretty()?;
```

### 6.3 加载模块但不要求 main

```rust
use rjs::load_module;

let exports = load_module("./story/characters.rjs")?;
let characters = exports.get("characters");
```

`load_module()` 返回指定模块公开导出的 `HashMap<String, serde_json::Value>`，不会要求该模块存在 `main`。

### 6.4 解析内存中的源码

```rust
use rjs::parse_source;

let exports = parse_source(r#"
export main {
  title = "Hello RJS",
  version = 1
}
"#)?;
```

`parse_source()` 不具备文件导入解析器；源码中如果有 `import` 会返回错误。

### 6.5 自定义导入加载器

```rust
use rjs::parse_source_with_loader;
use serde_json::{Value, json};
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

回调接收源码中的导入路径字符串，并返回被导入模块的公开符号映射。导入 JSON 时，映射中必须包含固定名称 `json`。该回调由调用方负责读取文件、解析内容及决定路径策略。

### 6.6 公共 API 摘要

| API | 作用 |
|---|---|
| `parse_file(path)` | 解析并执行入口 `.rjs`，要求 `export main` 对象 |
| `parse_file_json(path)` | 返回入口 `main` 的紧凑 JSON 字符串 |
| `load_module(path)` | 加载模块并返回公开导出，不要求 `main` |
| `parse_source(source)` | 执行内存源码，不支持 import |
| `parse_source_with_loader(source, loader)` | 使用调用方提供的加载器执行带 import 的源码 |
| `RjsDocument::main()` | 获取 `main` 的 `serde_json::Value` 引用 |
| `RjsDocument::exports()` | 获取入口模块公开导出映射 |
| `RjsDocument::main_json()` | 序列化 `main` 为紧凑 JSON |
| `RjsDocument::main_json_pretty()` | 序列化 `main` 为缩进 JSON |

## 7. VS Code 支持

项目包含 `vscode/` 扩展源码。当前提供：

- `.rjs` 文件识别与语法高亮。
- 轻量级语法诊断。
- 关键字及当前文件声明的补全。
- Hover 提示。
- 文档符号列表（Outline）。
- 基于静态扫描的定义跳转，包括部分导入定义定位。

构建检查与打包：

```bash
cd vscode
npm install
npm run check
npx vsce package
```

重要限制：当前 LSP 的诊断和符号分析由 JavaScript 代码独立实现，并不是直接调用 Rust 解析器。它属于编辑器辅助分析，不等同于运行时校验；复杂语法或边界情况可能与 Rust 核心的实际行为不完全一致。最终结果以 Rust 运行时为准。

## 8. 能做什么 / 不能做什么

### 能做什么

- 将 RJS 文件解析为 JSON 数据。
- 通过相对路径拆分和导入 RJS 模块。
- 导入普通 JSON 配置文件。
- 使用私有顶层数据组织模块内部逻辑。
- 使用公开对象导出模块数据。
- 使用结构类型、联合类型和数组类型进行运行时数据校验。
- 使用具名函数、参数、可变参数、条件分支、循环和 `return` 计算数据。
- 在 Rust 中通过库 API 嵌入运行时，或使用 CLI 独立执行。

### 不能做什么（当前版本）

- 不负责解密 VLG 加密资源；本项目只读明文 UTF-8 文件。
- 不依赖也不提供 Tauri、VLG 资源系统或应用框架集成。
- 不能执行 JavaScript、Rust、Shell 或其他外部代码。
- 不能进行网络请求、数据库访问、系统调用、文件写入或任意 I/O；语言运行时没有这些内置能力。
- 不支持异步、线程、协程、事件循环或定时器。
- 不支持函数作为普通值保存、传递或动态调用；`()` 箭头块是立即执行表达式。
- 不支持带参数箭头函数、匿名函数表达式以外的闭包捕获语义、默认参数、命名参数、返回类型标注或函数重载。
- 不支持类、继承、接口、泛型、枚举、异常捕获、模块循环依赖。
- 不支持 `while`、`break`、`continue`、任意步长循环或循环嵌套控制关键字。
- 不支持对函数局部变量、函数返回值和运行中对象修改做完整静态类型检查。
- 不支持类型定义跨模块导入；模块导入的是公开运行时值。
- 不支持绝对路径 import；导入仅限 `.rjs` / `.json`。

## 9. 错误处理与注意事项

所有公开解析 API 使用 `Result<..., String>` 返回错误。常见错误包括：

- 文件不存在、无法读取或不是 UTF-8。
- JSON 文件格式错误。
- 导入路径不存在、扩展名不支持或发生循环导入。
- 未知变量、前向引用、未知函数或参数数量不匹配。
- 类型声明引用未知/后续类型，或数据不符合声明类型。
- `if` 缺少最终 `else`。
- 循环初值不是整数或超过最大迭代次数。
- 入口文件未导出对象 `main`。

建议在开发阶段保留清晰的目录结构，并从真实入口文件运行测试。编辑器诊断不能代替 Rust 运行时验证。

## 10. 与 VLG 加密版的关系

RJS Standalone 和 VLG 内置的加密资源版是两个不同项目/集成目标：

- Standalone：明文文件、标准文件系统、独立 Rust crate 与 CLI。
- VLG 集成版：保留 VLG 原有资源读取和解密链路，继续服务于加密资源。

不要用 Standalone 的 `parse_file()` 直接替换 VLG 原有的解密读取调用；否则加密资源会被当作 UTF-8 明文读取，无法正常解析。
