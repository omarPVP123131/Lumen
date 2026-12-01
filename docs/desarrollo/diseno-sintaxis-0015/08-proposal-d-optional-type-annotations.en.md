# Proposal D — Optional annotations, mandatory static checking

**English companion to the [Spanish proposal](06-propuesta-d-sintesis-coherente.md). Design only: not implemented, not an approved incompatible language revision.**

[Three English reading examples](09-reading-examples-calculator-tasks-expenses.en.md) · [Spanish examples](07-ejemplos-d-calculadora-tareas-gastos.md).

Both language surfaces have the same typing, value, transfer and control-flow rules. Differences in keywords do not introduce different capabilities.

## 1. Design direction

Use B's consistent annotation pattern, A's compact blocks and composable expressions, and C's emphasis on clear explanations. Do not retain competing spellings for the same role within each language surface.

The revision makes **parameter and return annotations optional**. This reduces repetitive headers, but requires a real static inference and polymorphism design. It is not dynamic typing and cannot be implemented merely by deleting parser requirements.

Classes, interfaces, generics, ordinary functions, functions with captured environments, both error mechanisms, threads and asynchronous capabilities remain in scope for the language. This partial proposal does not redesign them by omission.

## 2. Core syntax

```text
let count = 3;
let limit: integer = 10;
count = 4;

function add(a, b) {
    return a + b;
}

let total = add(10, 20);
let another = add(1.5, 2.5);
```

The first call has integer inputs and result; the second has floating-point inputs and result under the corresponding operator rules. The first call does not permanently choose types for later calls.

An annotation constrains a contract when useful:

```text
function add(a: float, b: float) {
    return a + b;
}
```

These `add` declarations are separate alternatives, not overloads being declared together.

### Variables and data fields

`let` introduces a variable. An optional `: Type` follows its name. Reassignment uses `=` without another `let`.

Data field types remain explicit in this revision:

```text
struct Task {
    title: string,
    completed: boolean
}

let tasks: array<Task> = [];
```

An empty list may need an annotation because it does not identify an element type on its own. Inference does not guess.

The target grammar does not permanently keep both `integer count = 3;` and `let count: integer = 3;` as equally preferred styles. Legacy support needs an explicit transition.

## 3. Parameters: what inference means

**Annotations are optional; static checking is not.** Information comes from operations in the body, calls and expected types.

1. Each concrete use must satisfy the body's operator, indexing, field and method requirements.
2. An invalid use is rejected before execution, pointing to the call and the incompatible operation.
3. Different calls may use different valid types. There is no first-call rule and no runtime-observation-based inference.
4. Operator rules remain authoritative. Omitting annotations does not add conversions or make every pair of operands valid.
5. Field access does not silently introduce structural record typing. These examples use known nominal structures such as `Task` and `Expense`; their types must be resolved before checking access.
6. Value passing, mutation, borrowing, captures and explicit source consumption keep their existing or separately specified rules. Omitting a type does not create an implicit borrow.
7. If available information is insufficient, request a localized annotation: for example an unresolved recursive cycle, a function value without enough context, or a module/FFI boundary requiring a concrete contract.
8. Shared mutable storage and captured environments must not be unsafely generalized to incompatible types. Generalization and mutation rules must be specified and tested before implementation.
9. Unused functions must still be checked for errors independent of parameter types, such as missing names. Type-dependent operations are checked when their uses are resolved; an unused generic body is not certified for all imaginable types.

The implementation may use polymorphic checking or known instantiations. Its exact inference algorithm, module representation and code-generation strategy are not selected by this document.

Partial annotations are allowed:

```text
function at(items, position: integer) {
    return items[position];
}
```

A useful static error example:

```text
function first(items) {
    return items[0];
}

first(42); // Reject before execution: integer does not support this indexing operation.
```

## 4. Return inference

```text
function greet() {
    print("hello");
}

function double(value) {
    return value * 2;
}
```

`greet` returns `void`. For `double`, accepted inputs and operator rules determine the result for each resolved use. No universal concrete result is invented without enough information.

- No value-bearing returns means `void`; `return;` may exit early.
- Value-bearing returns must determine a compatible result under the language's type rules.
- Every normally terminating path of a value-returning function must return a value. A path that propagates an error need not fabricate a successful result.
- Mixing `return;` with value-bearing returns is an error. Falling through does not invent `null`, an option or zero.
- An unresolved recursive result may require an annotation.
- The final expression is not implicitly returned.
- Public contracts may be annotated for clarity and stability; public visibility alone does not forbid inference.

Result constructors can contribute information across branches. `ok(value)` provides the successful type and `err(message)` provides the error type. A calculator called with floating-point operands and returning string errors can infer `result<float, string>`. If an absent branch type remains unresolved by context, an annotation is required instead of a dynamic fallback.

This function must be rejected:

```text
function price(discounted) {
    if discounted {
        return 80;
    }
} // The other normal path does not return a value.
```

## 5. Named functions and functions with an environment

```text
function double(value) {
    return value * 2;
}
```

Equivalent anonymous form, in a separate example:

```text
let double = function(value) {
    return value * 2;
};
```

Captured environment:

```text
let factor = 3;
let multiply = function(value) {
    return value * factor;
};
```

Named and anonymous functions share optional annotations and explicit returns. No additional pipe syntax or anonymous-only implicit return is added.

Copies of the same captured-function instance continue sharing that environment under the existing contract. Inference does not manufacture exclusive ownership or independently mutable environments.

## 6. Entry point without a ceremonial zero

```text
function main() {
    print("hello");
}
```

The proposed launcher calls `main` once. A normally completed `void` entry point means successful process exit, code 0. The launcher applies that rule; it does not turn a `void` function into an integer-returning function.

To choose an exit code:

```text
function main() {
    return 2;
}
```

An integer entry point must return an integer on every normal terminating path. Do not mix an explicit integer return on one path with fallthrough on another and assume zero. Other entry-point result types are outside this core proposal.

An unhandled error must not be reported as success. Its exact diagnostic and nonzero exit contract still need specification. Interaction with legacy top-level executable statements remains a migration decision; examples do not append a manual `main();` call.

## 7. Blocks and statements

```text
if count > 0 {
    print(count);
} else {
    print(0);
}

while count > 0 {
    count = count - 1;
}
```

Braces delimit blocks; semicolons terminate simple statements. No parallel `end if` or `end function` syntax is added. Newlines remain formatting rather than a new general statement-termination mechanism.

Explanations should identify structure explicitly, for example:

> Missing “}” to close function “add”, started at the indicated line.

## 8. Explicit transfer

The proposed English counterpart of Spanish `transferir` is **`move`**. This is a proposed reserved operation, not an already implemented alias or a redefinable ordinary function.

```text
let target = move(source);
process(move(source));
return move(source);
```

These are alternative contexts, not three successive transfers of the same variable.

- Evaluating `move(source)` obtains the value and consumes the source variable until successful full reassignment.
- Earlier copies and resource aliases remain valid.
- Consumption does not establish exclusive ownership, close a shared resource or promise zero physical copies.
- Later errors do not roll back an already evaluated transfer.
- A failed reassignment right-hand side does not restore availability.
- `move (source)` and `move(source)` have the same effect. Bare `move source` is not a second form in this proposal.

Initially only supported local variables and by-value parameters are eligible. Partial fields/indices, globals, borrowed parameters, incompatible active loans and consuming captured variables inside reinvocable functions are not enabled by default.

### Independent compound values

```text
let original = [1, 2];
let copy = original;
let target = move(original);
target[0] = 5;
print(copy);   // Expected [1, 2].
print(target); // Expected [5, 2].
original = [9, 9];
print(original);
```

For a shared TCP resource, an earlier alias still refers to the same resource after transfer; closing either surviving alias affects that shared resource.

### Branches and loops

```text
if send {
    process(move(data));
} else {
    print(data);
}
print(data); // Reject: one incoming path has consumed data.
```

The use inside `else` may be valid. The later use requires availability on every incoming path.

```text
while keep_going() {
    process(move(data));
}
```

Reject when a later iteration may reuse consumed `data` without guaranteed reassignment. Errors and loop exits must also be analyzed. A sequential “moved” flag is not sufficient control-flow analysis.

## 9. Partial grammar

```ebnf
Variable          = "let", Identifier, [ ":", Type ], "=", Expression, ";" ;
Parameter         = Identifier, [ ":", Type ] ;
Parameters        = Parameter, { ",", Parameter } ;
NamedFunction     = "function", Identifier, "(", [ Parameters ], ")",
                    [ ":", Type ], Block ;
AnonymousFunction = "function", "(", [ Parameters ], ")",
                    [ ":", Type ], Block ;
Block             = "{", { DeclarationOrStatement }, "}" ;
Return            = "return", [ Expression ], ";" ;
Transfer          = "move", "(", Identifier, ")" ;
```

Anonymous functions and transfer integrate as primary expressions. Type inference, valid return paths and transferable sources are semantic checks, not consequences of accepting this grammar.

Methods, constrained generics, interfaces and asynchronous signatures still require an explicit review before a complete revised language specification.

## 10. Spanish / English correspondence

| Spanish | English | Shared meaning |
|---|---|---|
| `sea` | `let` | Variable declaration |
| `funcion` | `function` | Function definition |
| `retornar` | `return` | Explicit function return |
| `principal` | `main` | Proposed entry-point name in each surface |
| `si` / `sino` | `if` / `else` | Conditional |
| `mientras` | `while` | Loop |
| `estructura` | `struct` | Nominal structure |
| `lista<T>` | `array<T>` | The same list value model, not different storage guarantees |
| `entero` / `decimal` | `integer` / `float` | Corresponding numeric types |
| `texto` / `booleano` / `vacio` | `string` / `boolean` / `void` | Corresponding types |
| `verdadero` / `falso` | `true` / `false` | Boolean literals |
| `resultado<T, E>` | `result<T, E>` | Explicit success/error result |
| `exito` / `error` | `ok` / `err` | Result constructors and patterns |
| `elegir` / `caso` | `match` / `case` | Pattern selection |
| `intentar` / `atrapar` | `try` / `catch` | The corresponding existing error mechanisms by context |
| `importar` | `import` | Module import |
| `imprimir` / `largo` | `print` / `len` | Output and collection length |
| `.agregar` | `.push` | Append to a list |
| `a_texto` | `to_text` | Text conversion; clean English alias proposed, not claimed available |
| `transferir` | `move` | Explicit transfer with source consumption; both proposed |

Many keyword pairs already exist in the project, but **the complete proposed programs are not supported merely because their individual words exist**. The project currently has the historical conversion alias `to_texto`; `to_text` is a proposed clean English alias that requires review, not a silently renamed existing API.

`move` is an English surface name, not a reason to explain Spanish semantics as literal movement. Spanish explanations should describe delivery, source availability and surviving aliases in natural Spanish.

## 11. Migration, evaluation and remaining work

This is not automatically additive:

- Uniform declarations and signatures require a broader grammar transition.
- Reserving `transferir` and `move` can conflict with old identifiers.
- Parameter inference requires new type-system work, module contracts and sound generalization with mutable state.
- Choosing entry-point behavior and a new conversion alias also needs explicit compatibility review.

Recommended direction: approve the syntax goal separately, then design an explicit edition/mode and a reviewable migration. Do not detect the grammar by guessing file style, reinterpret old calls as transfers, or retain several permanent canonical syntaxes. Edition selection and cross-module rules are still unresolved.

The Spanish document preserves the earlier provisional 91/100 assessment as historical context, **not a fresh score proving this revision better**. Optional parameters reduce visible annotation but increase inference complexity. Simplicity, comprehension and work speed need reevaluation with the revised examples. No runtime-performance benefit is claimed.

Before implementation: close inference/generalization rules, recursion and module boundaries; specify the complete affected grammar and bilingual names; resolve collisions and entry points; review valid and rejected examples; validate explanations with readers; then approve implementation scope and tests.

**Delivery state:** documentation only. No compiler changes, no console library implementation, no execution claim and no new version. VERSION remains 3.102.1.
