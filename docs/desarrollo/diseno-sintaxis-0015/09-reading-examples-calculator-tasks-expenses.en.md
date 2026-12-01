# Revised proposal D — Calculator, task list and expense tracker

**English reading examples; design only, not compiled programs.** [English specification](08-proposal-d-optional-type-annotations.en.md) · [Spanish counterparts](07-ejemplos-d-calculadora-tareas-gastos.md).

The three files below are independent. Parameter and return annotations are optional, but every resolved use must pass static checking. The first call does not choose types permanently for later calls. Explicit `return` is still required to return a value; a function without value returns infers `void`.

The launcher calls `main` once. Normal completion of a `void` entry point means successful process exit; no ceremonial `return 0;` is required. No manual `main();` is appended.

## Proposed console interface, not an implemented dependency

These examples import a **proposed** `console.nv`, corresponding to Spanish `consola.nv`. Neither library is implemented or supplied here as a runnable dependency.

| Call | Assumed design contract |
|---|---|
| `console_ask_text(prompt)` | Show the prompt and return one input line as `string`, without its final newline. |
| `console_ask_integer(prompt)` | Request a whole integer; explain invalid input and retry. |
| `console_ask_float(prompt)` | Request a floating-point number with a decimal point; explain invalid input and retry. |

Numeric readers must reject partial input and out-of-range values, not silently convert them to zero. End of input or a read failure propagates an error rather than retrying forever. The programs catch it to close the session.

`to_text` is a proposed clean English conversion alias. The project currently has the historical alias `to_texto`; this document does not claim `to_text` already works. Keyword correspondence and this naming decision are described in the specification.

---

## 1. Terminal calculator

Floating-point operands avoid confusing `5 / 2` with integer division. Division by zero and unknown operators are explicit error results.

### Proposed file: `calculator.nv`

```text
import "console.nv";

function calculate(a, operation, b) {
    if operation == "+" {
        return ok(a + b);
    }

    if operation == "-" {
        return ok(a - b);
    }

    if operation == "*" {
        return ok(a * b);
    }

    if operation == "/" {
        if b == 0.0 {
            return err("Cannot divide by zero.");
        }
        return ok(a / b);
    }

    return err("Unknown operator. Use +, -, * or /.");
}

function run() {
    print("CALCULATOR");

    while true {
        let operation = console_ask_text("Operator (+, -, *, /) or quit:");

        if operation == "quit" {
            return;
        }

        let a = console_ask_float("First number:");
        let b = console_ask_float("Second number:");
        let response = calculate(a, operation, b);

        match (response) {
            case ok(value): {
                print("Result: " + to_text(value));
            }
            case err(message): {
                print(message);
            }
        }
    }
}

function main() {
    try {
        run();
    } catch (reason) {
        print("The session ended because input ended or an error occurred.");
        print(reason);
    }
}
```

### How to read it

`calculate` omits all annotations. Calls supply two floating-point operands and a string operation. The body constrains them; `ok` and `err` jointly determine `result<float, string>` for those uses. If either component remains unresolved in another context, an annotation is required.

`run` and `main` infer `void`. `return;` exits a session without returning a value. `match` distinguishes successful calculations from expected domain errors. No explicit transfer is needed.

Expected interaction:

```text
Operator (+, -, *, /) or quit:
> /
First number:
> 5
Second number:
> 2
Result: 2.5
```

The exact displayed floating-point format depends on the conversion contract. This is not a promise of exact decimal arithmetic, financial precision or a new overflow policy.

---

## 2. Task list

Add, list, complete and remove tasks. User-facing positions start at 1, while list indices start at 0. Tasks live only for the session.

### Proposed file: `tasks.nv`

```text
import "console.nv";

struct Task {
    title: string,
    completed: boolean
}

function show_tasks(tasks) {
    if len(tasks) == 0 {
        print("There are no tasks yet.");
        return;
    }

    let index = 0;
    while index < len(tasks) {
        let task = tasks[index];
        let mark = "[ ] ";

        if task.completed {
            mark = "[x] ";
        }

        print(to_text(index + 1) + ". " + mark + task.title);
        index = index + 1;
    }
}

function add_task(tasks, title) {
    if title == "" {
        print("The title cannot be empty.");
        return tasks;
    }

    tasks.push(Task {
        title: title,
        completed: false
    });

    return tasks;
}

function complete_task(tasks, position) {
    let index = position - 1;

    if index < 0 || index >= len(tasks) {
        print("There is no task with that number.");
        return tasks;
    }

    let task = tasks[index];
    task.completed = true;
    tasks[index] = task;

    return tasks;
}

function remove_task(tasks, position) {
    let selected_index = position - 1;

    if selected_index < 0 || selected_index >= len(tasks) {
        print("There is no task with that number.");
        return tasks;
    }

    let remaining: array<Task> = [];
    let index = 0;

    while index < len(tasks) {
        if index != selected_index {
            remaining.push(tasks[index]);
        }
        index = index + 1;
    }

    return remaining;
}

function run() {
    let tasks: array<Task> = [];

    while true {
        print("1. View tasks");
        print("2. Add task");
        print("3. Complete task");
        print("4. Remove task");
        print("0. Quit");

        let choice = console_ask_text("Choose an option:");

        if choice == "0" {
            return;
        } else if choice == "1" {
            show_tasks(tasks);
        } else if choice == "2" {
            let title = console_ask_text("Task title:");
            tasks = add_task(tasks, title);
        } else if choice == "3" {
            show_tasks(tasks);
            let position = console_ask_integer("Task number:");
            tasks = complete_task(tasks, position);
        } else if choice == "4" {
            show_tasks(tasks);
            let position = console_ask_integer("Task number:");
            tasks = remove_task(tasks, position);
        } else {
            print("Unknown option.");
        }
    }
}

function main() {
    try {
        run();
    } catch (reason) {
        print("The session ended because input ended or an error occurred.");
        print(reason);
    }
}
```

### How to read it

Calls supply `array<Task>` and integer positions. The body checks indexing, fields and available operations. Transformations return updated arrays rather than silently mutating the caller's by-value variable.

`let tasks: array<Task> = [];` keeps an annotation because an empty array alone does not identify its element type. Copying a selected task, changing it and writing it back makes value semantics visible without introducing borrowing into this example.

Removal rebuilds an array instead of assuming an unspecified deletion method. This is not an optimal-implementation claim. `else if` is a conditional nested in the preceding `else`, not a new family of statements.

After adding two tasks and completing the first:

```text
1. [x] Buy bread
2. [ ] Read a chapter
```

Task numbers are positions, not permanent identities; removal renumbers following entries. There is no persistence, scheduling, synchronization or user management. A whitespace-only title is still accepted; normalization needs its own decision.

---

## 3. Expense tracker with a budget

Amounts use **integer cents**, avoiding approximate binary floating-point currency arithmetic. Input explicitly requests cents rather than hiding a currency parser not specified here. This is not production financial software.

### Proposed file: `expenses.nv`

```text
import "console.nv";

struct Expense {
    description: string,
    cents: integer
}

function total_spent(expenses) {
    let total = 0;
    let index = 0;

    while index < len(expenses) {
        total = total + expenses[index].cents;
        index = index + 1;
    }

    return total;
}

function record_expense(expenses, description, cents) {
    if description == "" {
        print("The description cannot be empty.");
        return expenses;
    }

    if cents <= 0 {
        print("The amount must be greater than zero.");
        return expenses;
    }

    expenses.push(Expense {
        description: description,
        cents: cents
    });

    return expenses;
}

function show_summary(expenses, budget) {
    let index = 0;

    while index < len(expenses) {
        let expense = expenses[index];
        print(expense.description + ": " + to_text(expense.cents) + " cents");
        index = index + 1;
    }

    let total = total_spent(expenses);
    let available = budget - total;

    print("Total: " + to_text(total) + " cents");

    if available >= 0 {
        print("Available: " + to_text(available) + " cents");
    } else {
        print("Over budget: " + to_text(total - budget) + " cents");
    }
}

function run() {
    let budget = console_ask_integer("Budget in cents:");

    while budget < 0 {
        print("The budget cannot be negative.");
        budget = console_ask_integer("Budget in cents:");
    }

    let expenses: array<Expense> = [];

    while true {
        print("1. Record expense");
        print("2. View summary");
        print("0. Quit");

        let choice = console_ask_text("Choose an option:");

        if choice == "0" {
            return;
        } else if choice == "1" {
            let description = console_ask_text("Description:");
            let cents = console_ask_integer("Amount in cents:");
            expenses = record_expense(expenses, description, cents);
        } else if choice == "2" {
            show_summary(expenses, budget);
        } else {
            print("Unknown option.");
        }
    }
}

function main() {
    try {
        run();
    } catch (reason) {
        print("The session ended because input ended or an error occurred.");
        print(reason);
    }
}
```

### How to read it

For these calls, `total_spent` infers `integer` and `record_expense` infers `array<Expense>`. `show_summary`, `run` and `main` infer `void`. A computed result needs `return total;`; a function that only prints does not need to return zero.

For a budget of 10000 cents and expenses of 1500 and 3200 cents:

```text
Transport: 1500 cents
Food: 3200 cents
Total: 4700 cents
Available: 5300 cents
```

All amounts and arithmetic results must fit in `integer`. This sample does not establish overflow handling or a general monetary policy. Data is lost when the session ends.

## Shared decisions

- Optional parameter and return annotations, not optional static checking.
- Annotate empty collections or unresolved contracts when necessary.
- Keep data field types explicit in this revision.
- Use explicit returns for values; no implicit last-expression return.
- Assign returned transformations to the caller's variable explicitly.
- Expected domain failures use `result`; session input failures are caught at the boundary.
- A caught session error is handled and the program ends normally. A program needing distinct exit statuses must return integers on every normal path of its integer `main`.
- No `move` is forced into an application that does not need explicit source consumption.

**Not done:** no compiler changes, console implementation, execution or migration approval. VERSION remains 3.102.1. These examples are for evaluating readability before implementation.
