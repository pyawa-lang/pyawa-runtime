// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 增强赋值里的下标目标（round 45 从 `stmt_assign.rs` 拆出，保持单文件 ≤800 行）。

use super::*;

impl Emitter {
    /// `x[key] += value` 的栈序（含动态切片键）。
    pub(crate) fn emit_aug_assign_subscript(
        &mut self,
        container: &Expression,
        key: &Expression,
        value: &Expression,
        target_span: Span,
        span: Span,
        oparg: u8,
    ) -> Result<(), CompileError> {
        // **增强赋值里动态切片键**（round 45；`x[a:b] += y`）：
        // 两段切片走 `BINARY_SLICE`＋`STORE_SLICE`；三段走 `BUILD_SLICE 3`＋
        // 通用 `BINARY_OP []`＋`STORE_SUBSCR`。先前 `emit_expression(key)`
        // 直接把切片字面量当普通表达式 ⇒ "切片字面量只能出现在下标里" ✗。
        if let Expression::SliceLiteral {
            lower,
            upper,
            step,
            span: slice_span,
        } = key
        {
            match step {
                None => {
                    match lower {
                        Some(lower) => self.emit_two_operands(container, lower)?,
                        None => {
                            self.emit_expression(container)?;
                            self.emit_optional(key, lower)?;
                        }
                    }
                    self.emit_optional(key, upper)?;
                    for _ in 0..3 {
                        self.emit_at(
                            target_span,
                            opcode::opcode("COPY").expect("COPY 在表里"),
                            3,
                        );
                    }
                    self.emit_named(target_span, "BINARY_SLICE", 0);
                    self.emit_expression(value)?;
                    self.emit_at(
                        span,
                        opcode::opcode("BINARY_OP").expect("BINARY_OP 在表里"),
                        oparg,
                    );
                    self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 4);
                    self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 3);
                    self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 2);
                    self.emit_named(target_span, "STORE_SLICE", 0);
                }
                Some(step) => {
                    match (lower, upper) {
                        (Some(lower), Some(upper)) => {
                            self.emit_two_operands(container, lower)?;
                            self.emit_two_operands(upper, step)?;
                        }
                        (Some(lower), None) => {
                            self.emit_two_operands(container, lower)?;
                            self.emit_optional(key, upper)?;
                            self.emit_expression(step)?;
                        }
                        (None, Some(upper)) => {
                            self.emit_expression(container)?;
                            self.emit_optional(key, lower)?;
                            self.emit_two_operands(upper, step)?;
                        }
                        (None, None) => {
                            self.emit_expression(container)?;
                            self.emit_optional(key, lower)?;
                            self.emit_optional(key, upper)?;
                            self.emit_expression(step)?;
                        }
                    }
                    self.emit_named(*slice_span, "BUILD_SLICE", 3);
                    self.emit_at(target_span, opcode::opcode("COPY").expect("COPY 在表里"), 2);
                    self.emit_at(target_span, opcode::opcode("COPY").expect("COPY 在表里"), 2);
                    self.emit_binary_op_subscript(target_span);
                    self.emit_expression(value)?;
                    self.emit_at(
                        span,
                        opcode::opcode("BINARY_OP").expect("BINARY_OP 在表里"),
                        oparg,
                    );
                    self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 3);
                    self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 2);
                    self.emit_at(
                        target_span,
                        opcode::opcode("STORE_SUBSCR").expect("STORE_SUBSCR 在表里"),
                        0,
                    );
                }
            }
        } else {
            self.emit_expression(container)?;
            self.emit_expression(key)?;
            self.emit_at(
                target_span,
                opcode::opcode("COPY").expect("COPY 在表里"),
                2,
            );
            self.emit_at(
                target_span,
                opcode::opcode("COPY").expect("COPY 在表里"),
                2,
            );
            self.emit_binary_op_subscript(target_span);
            self.emit_expression(value)?;
            self.emit_at(
                span,
                opcode::opcode("BINARY_OP").expect("BINARY_OP 在表里"),
                oparg,
            );
            self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 3);
            self.emit_at(target_span, opcode::opcode("SWAP").expect("SWAP 在表里"), 2);
            self.emit_at(
                target_span,
                opcode::opcode("STORE_SUBSCR").expect("STORE_SUBSCR 在表里"),
                0,
            );
        }
        Ok(())
    }
}
