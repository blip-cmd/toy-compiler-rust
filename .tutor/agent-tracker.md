# Tutor tracker (agent-owned)

Mode: tutor
Current: Level 1 complete (ready to commit 1.21-1.22, tag v0.1, and start Level 2)
Last session: 2026-12-26, Passed Checkpoint B (5/5 whole-pipeline questions: stage dataflow, brackets/precedence, Box<Expr>, error stage boundaries, topic-to-file mapping). Created LESSONS.md and updated README overview for v0.1.

## Diagnostic results
| Topic | Rating (none, shaky, solid) | Evidence |
|---|---|---|
| Compiler pipeline | solid | Repo already contains the planned library/main split and README progress list |
| Rust basics | solid | `src/lib.rs` and `src/main.rs` compile; comfortable with enums, structs, impl, Option, Result, pattern matching, unwrap vs unwrap_err |
| Lexer stage (tokens, scanning, errors) | solid | Completed TokenKind (1.3), Token struct with coords (1.4), advance/peek navigation (1.5), single-character tokens (1.6), integers with overflow handling (1.7), error caret formatting (1.8) |

## Misconceptions log
| Date | Step | Misconception | Correction given | Re-check passed |
|---|---|---|---|---|
| 2026-11-11 | 1.4 | Position tracking can wait | Lexer is sole stage reading raw characters, coordinates must be captured at scan time | yes |
| 2026-11-17 | 1.8 | Generic unwrap for Ok and Err | Result<T,E> has two distinct types; compile-time safety requires separate unwrapping or matching | yes |
| 2026-12-18 | 1.12 | Higher precedence sits at the root of the tree | Trees evaluate bottom-up; tighter operations sit deeper so they run first | yes |
| 2026-12-18 | 1.12 | CFG derivation wraps terminals inside-out | CFG rules only expand non-terminals top-down; recursion enables arbitrary nesting | yes |
| 2026-12-22 | 1.13 | Unsure which non-terminal goes inside parentheses (`term` vs `expr`) | Brackets reset precedence back to the top rule (`expr`) so `+`/`-` can sit inside `*`/`/` | yes |
| 2026-12-24 | 1.14 | Thought `left` needed `Box` because its computed value could exceed `i64` | Computed value is still `i64`; `Box<Expr>` is needed because the nested *type* has no fixed stack size at compile time | yes |
| 2026-12-24 | 1.14 | Used `Expr::Int(1) + right` (E0369) to build an AST node | We are constructing the `Expr::Binary` tree node, not evaluating `+` on `Expr` values | yes |
| 2026-12-24 | 1.14 | Thought non-`Copy` assignment overwrites `op1` with `op2` at runtime | Move invalidates `op1` at compile time (`use of moved value`); no overwrite or runtime surprise | yes |
| 2026-12-24 | 1.14 | Thought `{ ... }` puts data on the heap and `( ... )` puts it on the stack | `{}` vs `()` is just named vs unnamed fields; `Box<T>` is what allocates on the heap | yes |
| 2026-12-25 | 1.15 | Unsure why `pos + 1 < len` works (thought it skipped index 0) | `pos + 1` checks if the *next* index is still inside the list before moving; `pos` still starts at 0 | yes |
| 2026-12-25 | 1.17 | Thought both `(8 - 3) - 2` and `8 - (3 - 2)` give the same answer | Subtraction and division depend on grouping; same-level operators group left to right (left-associative), verified on `20 / 10 / 2` | yes |
| 2026-12-26 | 1.20 | Thought `?` panics on `Err` (mixed up `?` with `.unwrap()`) | `.unwrap()` panics/crashes on `Err`; `?` does `return Err(e)` safely without panicking so the caller can handle it | yes |
| 2026-12-26 | 1.22 | Thought `eval` calls `Parser` which calls `Lexer` | `main` runs a one-way assembly line (`Lexer -> Parser -> eval`) passing plain data structures so stages stay decoupled | yes |

## Question log (one line each)
| Date | Step | Question type | Result (right, partly, wrong) |
|---|---|---|---|
| 2026-11-11 | 1.2 | Recall: derive Debug, enums vs strings, pub mod | partly |
| 2026-11-11 | 1.3 | Recall: Int payload vs operators, EOF utility | right |
| 2026-11-11 | 1.4 | Design: Token position timing and coordinate prediction | partly |
| 2026-11-11 | 1.5 | Design: advance vs peek, SSOT for position | right |
| 2026-11-11 | 1.6 | Design: Lexer whitespace skipping and start column semantics | right |
| 2026-11-17 | 1.7 | Explain: Maximal munch and integer overflow handling | right |
| 2026-11-17 | 1.8 | Explain: Result vs panic, caret spacing calculation | right |
| 2026-11-24 | 1.9 | Explain: CLI vs library split, pipeline observability, argv[0] | right |
| 2026-11-25 | 1.10 | Explain: golden tests, invalid inputs, integration test visibility | partly |
| 2026-11-25 | 1.11 | Checkpoint A: tokens vs lexemes, maximal munch, positions, Result errors, explain-back | right |
| 2026-12-18 | 1.12 | Explain/Predict: precedence, CFGs, ambiguity, associativity | partly |
| 2026-12-22 | 1.13 | Design/Explain: EBNF grammar rules (assisted, rung 4) and `%` variant check | right |
| 2026-12-24 | 1.14 | Explain/Predict: AST purpose, enum variants, stack vs heap, Box<Expr>, flat-tree check | partly |
| 2026-12-24 | 1.14 | Re-check: move compile error, Box<T> heap vs tuple/struct syntax | right |
| 2026-12-25 | 1.15 | Design/Build: Parser struct, `&Token` peek, `advance()` clamping, `#[cfg(test)]`, unit test passing | right |
| 2026-12-25 | 1.16 | Build/Explain: `parse_primary` for `Int` and `(` `expr` `)`, `?` shorthand, `parses_int_and_parens` test | right |
| 2026-12-25 | 1.17 | Pre-check/Build/Review: left-associativity (`8-3-2`, `20/10/2`), loop vs right-recursion, `parse_term` and `parse_expr` implemented and passing | partly |
| 2026-12-25 | 1.18 | Assisted (code written for owner review): `parse()` trailing-token check and error position tests | right |
| 2026-12-25 | 1.19 | Assisted (CLI written for owner review): `--dump-ast` in `src/main.rs` | right |
| 2026-12-25 | 1.20 | Assisted (written for owner review): `eval(&Expr)` in `src/eval.rs` and CLI evaluation | right |
| 2026-12-26 | 1.21 | Assisted (delegable harness/CI): end-to-end golden suite (`tests/eval_cases/`) + `.github/workflows/ci.yml` + `cargo fmt` | right |
| 2026-12-26 | 1.22 | Checkpoint B: 5-question whole-pipeline quiz + `LESSONS.md` | right |

## Decisions confirmed by the owner
- Language: Rust
- Repo layout: standard Cargo project
- Teaching style: include visuals (ASCII trees, memory diagrams, side-by-side maps) by default
- Pacing preference (2026-12-25): use plain, everyday words, concrete step-by-step traces, tiny code pieces, and at most one simple question at a time

## Next session plan
1. Commit Steps 1.21-1.22, create git tag `v0.1`, and push (`git push && git push --tags`).
2. Expand Level 2 (Variables and statements: `let`, assignment, `print`, unary minus, symbol table) into concrete steps for owner approval.
