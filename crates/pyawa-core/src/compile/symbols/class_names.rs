// SPDX-FileCopyrightText: 2026 hyhpdyr
// SPDX-License-Identifier: MIT OR Apache-2.0
//! 类体 Namespace 中**会产生类名字**的绑定（round 44；用于区分类内局部与闭包自由变量）。

use super::*;

/// 收集类体**本层**绑定的名字（不进入嵌套 `def`／`class` 的体）。
/// 全局／`nonlocal` 声明由调用方扣掉；`del x` 也算（CPython 的类体 `del x` 走 `DELETE_NAME`，
/// 且使 `x` 不再从闭包取，见 `test_scope.testClassNamespaceOverridesClosure`）。
pub(crate) fn collect_class_namespace_names(statements: &[Statement], out: &mut Vec<String>) {
    for statement in statements {
        match statement {
            Statement::Assign { target, .. } => push_bound_name(out, target),
            Statement::Annotation { name, .. } => push_bound_name(out, name),
            Statement::AugAssign {
                target: AugTarget::Name(name, _),
                ..
            } => push_bound_name(out, name),
            Statement::NullCoalesceAssign { name, .. } => push_bound_name(out, name),
            Statement::AssignChained { targets, .. } => {
                for target in targets {
                    collect_expr_target_names(target, out);
                }
            }
            Statement::AssignTuple {
                targets, chain, ..
            } => {
                for (target, _) in targets {
                    collect_expr_target_names(target, out);
                }
                for target in chain {
                    collect_expr_target_names(target, out);
                }
            }
            Statement::Delete { targets, .. } => {
                for target in targets {
                    collect_expr_target_names(target, out);
                }
            }
            Statement::TypeAlias { binding, .. } => push_bound_name(out, binding),
            Statement::Def { binding, .. } => push_bound_name(out, binding),
            Statement::Class { binding, .. } => push_bound_name(out, binding),
            Statement::Import { items, .. } => {
                for (module, alias) in items {
                    let dest = alias.clone().unwrap_or_else(|| {
                        module.split('.').next().unwrap_or(module).to_owned()
                    });
                    push_bound_name(out, &dest);
                }
            }
            Statement::ImportFrom { names, .. } => {
                for (name, alias) in names {
                    push_bound_name(out, alias.as_deref().unwrap_or(name));
                }
            }
            Statement::For {
                target,
                tuple_targets,
                body,
                else_body,
                ..
            } => {
                if !target.is_empty() {
                    push_bound_name(out, target);
                }
                for item in tuple_targets {
                    collect_for_target_names(item, out);
                }
                collect_class_namespace_names(body, out);
                collect_class_namespace_names(else_body, out);
            }
            Statement::With { items, body, .. } => {
                for (_, target) in items {
                    if let Some(target) = target {
                        collect_for_target_names(target, out);
                    }
                }
                collect_class_namespace_names(body, out);
            }
            Statement::Try {
                body,
                handlers,
                else_body,
                finally_body,
                ..
            } => {
                collect_class_namespace_names(body, out);
                for handler in handlers {
                    if let Some(name) = &handler.name {
                        push_bound_name(out, name);
                    }
                    collect_class_namespace_names(&handler.body, out);
                }
                collect_class_namespace_names(else_body, out);
                collect_class_namespace_names(finally_body, out);
            }
            Statement::If {
                then_body,
                else_body,
                ..
            } => {
                collect_class_namespace_names(then_body, out);
                collect_class_namespace_names(else_body, out);
            }
            Statement::While { body, else_body, .. } => {
                collect_class_namespace_names(body, out);
                collect_class_namespace_names(else_body, out);
            }
            Statement::Match { cases, .. } => {
                for case in cases {
                    collect_pattern_names(&case.pattern, out);
                    collect_class_namespace_names(&case.body, out);
                }
            }
            _ => {}
        }
    }
}
/// 把类体的 Namespace 绑定与 `nonlocal` 声明装进 emitter（round 44）。
pub(crate) fn prepare_class_scope(emitter: &mut Emitter, body: &[Statement]) {
    let mut class_locals = Vec::new();
    collect_class_namespace_names(body, &mut class_locals);
    let mut class_nonlocals = Vec::new();
    collect_nonlocals(body, &mut class_nonlocals);
    class_locals.retain(|name| {
        !emitter.global_names.iter().any(|global| global == name)
            && !class_nonlocals.iter().any(|local| local == name)
    });
    emitter.class_locals = class_locals;
    emitter.class_nonlocals = class_nonlocals;
}

