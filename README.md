# Toy Compiler in Rust

[![CI](https://github.com/blip-cmd/toy-compiler-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/blip-cmd/toy-compiler-rust/actions/workflows/ci.yml)

My small compiler designed and built in Rust, with no parser generators or other external crates, to learn compiler engineering one stage at a time.

**Status: Level 1 (`v0.1`) complete.** The integer arithmetic calculator runs end to end (lexer, recursive-descent parser, AST, tree-walking evaluator, golden test suites, and CI). Semantic analysis, variables, control flow, and bytecode IR come in later levels. The checklist below tracks every step.

Rust was chosen for explicit memory layout, algebraic data types (`enum`) and exhaustive pattern matching (`match`).

[A course mapping from my school time](https://notebook.google.com/notebook/b7362179-7b82-44e8-8f9b-98052c9afc48/artifact/6c0c25f7-5c4a-4335-a94c-51f13bd9f572)

## What works today

- Tokens: integers (`i64`), `+ - * /`, parentheses and end of file, defined in [src/token.rs](src/token.rs).
- A hand-written lexer with 1-based line and column tracking and integer overflow checks, in [src/lexer.rs](src/lexer.rs).
- EBNF grammar ([docs/grammar.ebnf](docs/grammar.ebnf)), recursive AST ([src/ast.rs](src/ast.rs)), and a recursive-descent parser with operator precedence, left-associativity, and trailing-token checks ([src/parser.rs](src/parser.rs)).
- A tree-walking evaluator with division-by-zero and checked-overflow handling, in [src/eval.rs](src/eval.rs).
- Errors as values: invalid syntax and bad tokens return a `CompileError` rendered with the source line and a caret; runtime errors exit cleanly without panicking.
- Lexer and end-to-end golden test suites in [tests/golden.rs](tests/golden.rs), plus GitHub Actions CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) running `rustfmt`, `clippy -D warnings`, and `cargo test`.
- Stage-by-stage notes in [LESSONS.md](LESSONS.md) and language spec in [docs/spec.md](docs/spec.md).

## Tech stack

Rust (2024 edition), Cargo, no dependencies.

## How to run

```bash
git clone https://github.com/blip-cmd/toy-compiler-rust.git
cd toy-compiler-rust
cargo test                              # unit + golden tests
cargo run -- "12 + 3 * (4 - 1)"         # evaluates and prints 21
cargo run -- --dump-tokens "1 + 2"      # prints lexer tokens
cargo run -- --dump-ast "1 + 2 * 3"     # pretty-prints the AST
```

## What comes next (Level 2)

- Variables (`let`, assignment), `print` statements, unary minus (`-3`), and a symbol table / environment.

## Planned architecture

```text
Source Code
    │
    ▼ (Lexer)
Token Stream
    │
    ▼ (Parser)
Abstract Syntax Tree (AST)
    │
    ▼ (Semantic Analyzer)
Decorated AST / Type Checked
    │
    ▼ (Evaluator / IR Lowering)
Execution / Bytecode / Machine Code
```

## Progress

### Level 0: Setup and plan
- [x] 0.1 Diagnostic
- [x] 0.2 Pipeline picture
- [x] 0.3 Blank folder to first commit
- [x] 0.4 Push to GitHub
- [x] 0.5 README plan
- [x] 0.6 Level 1 language spec
- [x] 0.7 Library and main

### Level 1: Arithmetic calculator
- [x] 1.1 Tokens in theory
- [x] 1.2 First file, first lines (`src/token.rs`)
- [x] 1.3 Finish the token kinds
- [x] 1.4 Token with position
- [x] 1.5 Lexer skeleton
- [x] 1.6 Single-character tokens
- [x] 1.7 Integers
- [x] 1.8 Lexer errors
- [x] 1.9 Dump tokens (`--dump-tokens`)
- [x] 1.10 Lexer golden tests
- [x] 1.11 Checkpoint A
- [x] 1.12 Grammar in theory
- [x] 1.13 Write the EBNF (`docs/grammar.ebnf`)
- [x] 1.14 The AST (`src/ast.rs`)
- [x] 1.15 Parser skeleton
- [x] 1.16 Primary expressions
- [x] 1.17 Precedence and associativity
- [/] 1.18 Parse errors
- [/] 1.19 Dump AST (`--dump-ast`)43
- [/] 1.20 Tree-walking evaluator
- [/] 1.21 End-to-end tests and CI
- [x] 1.22 Checkpoint B and tag `v0.1`

"[/]" means i didn't hand type code's syntax for the majority of that edit. 