# Getting Started

## Installation

Add MinInter to your `Cargo.toml`:

```toml
[dependencies]
mininter = { version = "0" }
```

## Running Scripts

A live shell can be installed (it is not required for it to work within cargo projects) with the following command

```bash
cargo install mininter-shell
```

You can then execute miniscript:

### From a file

```bash
mininter-shell script.ms
```

### REPL

```bash
mininter-shell
```

This opens an interactive prompt where you can type MiniScript code line by line.

## Hello World

```miniscript
print "Hello, World!"
```

## A Taste of MiniScript

```miniscript
// Variables (no declaration keyword needed)
x = 42
name = "MinInter"

// Functions
square = function(n)
    return n * n
end function

print square(x)  // 1764

// Lists
colors = ["red", "green", "blue"]
for c in colors
    print c
end for

// Maps (objects)
person = {}
person.name = "Alice"
person.age = 30
person.present = function
    print "Hello, my name is " + self.name + " and I am " + self.age + " yo !"
end function
person.present  // Hello, my name is Alice ans I am 30 yo !
```
