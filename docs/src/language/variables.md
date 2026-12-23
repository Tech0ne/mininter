# Variables & Assignment

Variables are created by assignment — no declaration keyword needed.

```miniscript
x = 42
name = "Alice"
items = [1, 2, 3]
```

## Scope

Variables assigned inside a function are local to that function. Variables assigned at the top level are globals.

```miniscript
x = "global"

test = function
    x = "local"       // creates a LOCAL x
    print x            // local
end function

test
print x                // global (unchanged)
```

## Multiple Assignment

MiniScript does not support multiple assignment in one statement. Each variable gets its own line.

## Augmented Assignment

```miniscript
x = 10
x += 5
```
