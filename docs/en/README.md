# RJS Documentation (English)

**Version: Standalone 0.5.0**  
**Project: Referenced JSON Script**

> This document describes only the standalone plaintext runtime in this repository. It has no dependency on VLG, Tauri, or AES decryption. The encrypted RJS integration retained by VLG is a separate project/integration and is not replaced by this crate.

## 1. What is RJS?

RJS is a lightweight scripting language whose primary output is structured JSON data. It lets you keep data, module imports, type constraints, and small computation routines in `.rjs` files, then evaluate them into JSON objects.

Typical use cases:

- Structured data for characters, chapters, items, dialogue metadata, and application configuration.
- Splitting large data sets into modules and importing explicitly exported values.
- Reading settings from ordinary JSON files.
- Building or transforming JSON data with functions, conditions, and loops.
- Loading RJS from Rust and obtaining `serde_json::Value` or serialized JSON.

RJS is not a general-purpose systems language and is not a JavaScript replacement. Its runtime produces JSON data, not arbitrary Rust objects or executable programs.

## 2. Build and run

### Requirements

- A Rust toolchain supporting Edition 2024.
- Node.js 18+ and npm for developing or packaging the VS Code extension.

### Build the CLI

From the repository root:

```bash
cargo build --release
```

Run the example:

```bash
cargo run -- examples/character-list.rjs
cargo run -- examples/character-list.rjs --pretty
```

The executable is named `rjs`. CLI syntax:

```text
rjs <entry.rjs> [--pretty]
```

The CLI loads and evaluates the entry file and its imports, then writes the entry module's `main` export as JSON to stdout. `--pretty` enables indented output. Errors are written to stderr and produce a non-zero exit code.

## 3. RJS file structure

A typical entry `.rjs` file contains:

1. `import` statements for RJS modules or JSON files.
2. `type` declarations.
3. `func` declarations.
4. Top-level assignments for module-private values.
5. `export` declarations for public objects. An entry file must export `main`.

Example:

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

// A top-level assignment without `export` is private to this module.
privateTitle = "Character List"

export main: { title: string, region: string, characters: Character[] } {
  title = privateTitle,
  region = conf.region,
  characters = itemData
}
```

Every `export` value must be an object. `parse_file()` additionally requires the entry module to export an object named `main`.

## 4. Imports and modules

### 4.1 Importing RJS modules

```rjs
import { characterList } from "./characters.rjs"
import { characterList as characters } from "./characters.rjs"
```

The imported module must explicitly export the requested symbol. A top-level value without `export` is private to its defining module and cannot be imported elsewhere.

### 4.2 Importing JSON

The fixed imported symbol for a JSON file is `json`, and it must be aliased:

```rjs
import { json as config } from "./config.json"

export main {
  region = config.region
}
```

Do not import the JSON symbol without an alias, and do not use a source symbol other than `json`. A JSON file is imported as one `json` value.

### 4.3 Path rules

- The entry path may be absolute or relative to the process working directory.
- An import is resolved relative to the directory of the file containing that import. Nested imports follow the same rule.
- Import specifiers must be relative; absolute import paths are rejected.
- `..` may be used to reach a parent or sibling directory. Paths are canonicalized and the target file is checked.
- Only `.rjs` and `.json` imports are supported.
- Files are read as plaintext UTF-8. No decryption is performed.
- Cyclic RJS imports are detected and reported.
- All imports in a module must appear before its first `export`.

## 5. Language syntax

### 5.1 Comments

```rjs
// Single-line comment
/* Multi-line
   comment */
```

### 5.2 Values

RJS supports JSON values: strings, numbers, booleans, `null`, arrays, and objects.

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

Object literals use `=` for field values; object type declarations use `:` for field types. Strings use double quotes and support these escapes: `\\`, `\"`, `\n`, `\r`, `\t`, and `\0`.

### 5.3 Private values and public exports

```rjs
internalConfig = { region = "JP" }

export metadata {
  version = "1.0"
}
```

`internalConfig` is private to this module. `metadata` is public and may be imported by another RJS module. Exported values must be objects.

### 5.4 Type declarations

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

Built-in types:

| Type | Meaning |
|---|---|
| `string` | String |
| `number` | Number |
| `bool` | Boolean |
| `null` | Null value |
| `array` | Array with arbitrary element types |
| `object` | Object |
| `any` | Any JSON value |

Other forms:

- `Item[]`: every element must match `Item`.
- `string[]`: array of strings.
- `[]`: array of arbitrary values; equivalent to `any[]`.
- `string | null`: union; either alternative is accepted.
- `{ name: string, age: number }`: object shape type.

Type-system limits:

- A custom type must be declared before another type references it; forward type references are not supported.
- Every field declared by an object type is required and must match its type. Additional fields are allowed.
- Types are module-local and are not exported through `import`.
- Runtime checks apply to top-level private values, exported values, and function parameters. There is no complete static type checking for function-local variables, later object mutations, or function return values.
- Generics, inheritance, interfaces, enums, optional-field syntax, and type inference are not supported.

### 5.5 Functions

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

- Declare functions with `func name(...) { ... }`.
- Arguments are positional. Parameter type annotations are optional.
- Any number of fixed parameters is supported.
- The final parameter may be variadic, e.g. `func collect(first: number, ...rest: string) { ... }`. Inside the function, `rest` is an array.
- `return` exits the current function immediately. A bare `return` returns `null`.
- Default arguments, named arguments, return-type annotations, overloads, and recursive closures are not supported.
- Only named functions visible at the current execution point can be called. Arbitrary expressions that evaluate to functions cannot be called.
- A function can mutate accessible outer objects or arrays through member/index assignment. A plain name assignment inside a function (for example, `temp = []`) creates a local variable; it does not directly overwrite a same-named global.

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

- `if` is only allowed inside a function or an immediately executed arrow block.
- Every branch chain must end with a final `else`.
- `else if` is supported.
- `if` can also be used as an expression, subject to the same execution-context and final-`else` rules.

### 5.7 for loops

```rjs
func makeNumbers() {
  values = []
  for (i = 0, i < 5, i++) {
    values[i] = i
  }
  return values
}
```

Syntax: `for (variable = integer_initial_value, condition, variable++ or variable--) { ... }`

- Loops are only allowed inside a function or immediately executed arrow block.
- The update variable must be the same as the initializer variable.
- Only `i++` and `i--` are supported. `i += 2` and arbitrary step expressions are not.
- The initial value must be an integer.
- A loop is limited to 1,000,000 iterations; exceeding the limit is an error.
- `return` exits the current function and terminates the loop.

### 5.8 Immediately executed arrow blocks

```rjs
export main {
  total = (() => {
    temp = 10
    return temp + 5
  })
}
```

Only the no-parameter form `() => { ... }` is supported. It executes immediately when evaluated and produces the block result as the expression value. It is not a function object that can be stored, passed around, or called later. Temporary variables in the block are discarded after execution.

### 5.9 Arrays, objects, and access

```rjs
func build() {
  data = [{ name = "A" }, { name = "B" }]
  data[0].name = "Alpha"
  data[2] = { name = "C" }
  return data
}
```

Supported operations:

- Array literals: `[...]`.
- Object literals: `{ key = value }`.
- Member access: `object.field`.
- Array indexing: `array[index]`.
- Assignment to object fields and array indexes.
- `.len()` on arrays, strings, and objects.

Array indexes must be non-negative integers. Reading an out-of-range index is an error. Assigning beyond the current array length fills intermediate positions with `null`.

`.len()` takes no arguments and returns the number of array elements, Unicode characters in a string, or fields in an object.

### 5.10 Operators

| Category | Operators |
|---|---|
| Unary | `!`, `-` |
| Arithmetic | `+`, `-`, `*`, `/`, `%` |
| Comparison | `>`, `<`, `>=`, `<=`, `==`, `!=` |
| Logical | `&&`, `||` |

`+` concatenates strings if either operand is a string; otherwise it performs numeric addition. Logical operators short-circuit and return booleans. False-like values are `null`, `false`, numeric `0`, the empty string, an empty array, and an empty object. Other values are truthy.

## 6. Using the Rust library

Add a local path dependency to another Rust project's `Cargo.toml`:

```toml
[dependencies]
rjs = { path = "../RJS" }
```

If the crate is published later, replace the path dependency with the published version requirement.

### 6.1 Parse an entry file

```rust
use rjs::parse_file;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = parse_file("./story/main.rjs")?;

    // `main` is a serde_json::Value
    let main_value = document.main();
    println!("{main_value:#}");

    // All public exports from the entry module
    for (name, value) in document.exports() {
        println!("{name}: {value}");
    }
    Ok(())
}
```

`parse_file(path)` reads a plaintext UTF-8 `.rjs` file, resolves and evaluates RJS/JSON imports, and returns `Result<RjsDocument, String>`. The entry module must export an object named `main`.

### 6.2 Get a JSON string

```rust
use rjs::parse_file_json;

let json = parse_file_json("./story/main.rjs")?;
```

This returns compact JSON for `main`. For pretty output:

```rust
let document = rjs::parse_file("./story/main.rjs")?;
let pretty = document.main_json_pretty()?;
```

### 6.3 Load a module without requiring main

```rust
use rjs::load_module;

let exports = load_module("./story/characters.rjs")?;
let characters = exports.get("characters");
```

`load_module()` returns the module's public exports as `HashMap<String, serde_json::Value>` and does not require a `main` export.

### 6.4 Evaluate source text in memory

```rust
use rjs::parse_source;

let exports = parse_source(r#"
export main {
  title = "Hello RJS",
  version = 1
}
"#)?;
```

`parse_source()` has no import resolver. Source containing `import` returns an error.

### 6.5 Provide a custom import loader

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

The callback receives the import string from the source and returns a map of exported symbols. For a JSON import, that map must contain the fixed `json` key. The caller is responsible for reading files, parsing content, and applying its own path policy.

### 6.6 Public API reference

| API | Purpose |
|---|---|
| `parse_file(path)` | Parse/evaluate an entry `.rjs`; requires exported `main` object |
| `parse_file_json(path)` | Return compact JSON for entry `main` |
| `load_module(path)` | Load a module's public exports; `main` is not required |
| `parse_source(source)` | Evaluate in-memory source without imports |
| `parse_source_with_loader(source, loader)` | Evaluate source with a caller-provided import loader |
| `RjsDocument::main()` | Borrow the `main` value as `serde_json::Value` |
| `RjsDocument::exports()` | Borrow the entry module's public export map |
| `RjsDocument::main_json()` | Serialize `main` as compact JSON |
| `RjsDocument::main_json_pretty()` | Serialize `main` as pretty JSON |

## 7. VS Code support

The repository includes the extension source under `vscode/`. Current features:

- `.rjs` language recognition and syntax highlighting.
- Lightweight syntax diagnostics.
- Completion for keywords and declarations in the current file.
- Hover information.
- Document symbols / Outline.
- Static-scan-based definition navigation, including some imported definitions.

Check and package it with:

```bash
cd vscode
npm install
npm run check
npx vsce package
```

Important limitation: LSP diagnostics and symbol analysis are implemented separately in JavaScript; they do not directly invoke the Rust parser. They are editor assistance, not runtime validation. Complex syntax and edge cases may differ from the Rust runtime. The Rust runtime is authoritative.

## 8. What RJS can and cannot do

### Supported

- Parse RJS files into JSON data.
- Split data across RJS modules and import them with relative paths.
- Import ordinary JSON configuration files.
- Keep module-private top-level values.
- Export public object values.
- Validate data at runtime with object, union, and array types.
- Compute data using named functions, parameters, variadic parameters, conditions, loops, and `return`.
- Embed the runtime in Rust or execute it with the standalone CLI.

### Not supported in this version

- Decrypting VLG-encrypted resources. This project reads plaintext UTF-8 files only.
- VLG resource APIs, Tauri APIs, or application-framework integration.
- Executing JavaScript, Rust, shell commands, or arbitrary external code.
- Network requests, database access, system calls, file writes, or arbitrary I/O; the language runtime provides no such built-ins.
- Async execution, threads, coroutines, event loops, or timers.
- Storing, passing, or dynamically invoking functions as ordinary values. `() => { ... }` is an immediately executed expression.
- Arrow functions with parameters, default/named arguments, return-type annotations, or function overloading.
- Classes, inheritance, interfaces, generics, enums, exception handling, or cyclic module dependencies.
- `while`, `break`, `continue`, arbitrary loop steps, or loop-control keywords.
- Complete static type checking of function locals, return values, or mutations performed during execution.
- Importing type declarations across modules; imports expose runtime values only.
- Absolute import paths; only `.rjs` and `.json` imports are supported.

## 9. Errors and practical notes

All public parsing APIs return `Result<..., String>`. Common errors include missing/unreadable files, invalid UTF-8 or JSON, unresolved imports, unsupported extensions, cyclic imports, unknown names, forward references, unknown functions, argument-count mismatches, unknown/forward type references, type mismatches, missing final `else`, invalid loop initialization, iteration-limit violations, and a missing/non-object `main` export.

Keep a clear project directory layout and test from the real entry file. Editor diagnostics do not replace runtime validation.

## 10. Relationship to the VLG encrypted integration

RJS Standalone and the encrypted RJS integration retained by VLG are separate targets:

- Standalone: plaintext files, standard filesystem access, independent Rust crate and CLI.
- VLG integration: keeps VLG's existing resource-reading and decryption pipeline for encrypted resources.

Do not replace VLG's existing decryption-aware read call with Standalone's `parse_file()`. Doing so would make encrypted resource bytes be treated as plaintext UTF-8 and they would not parse correctly.
