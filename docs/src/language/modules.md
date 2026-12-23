# Modules

The `mod` keyword loads an external MiniScript file as a module.

```miniscript
mod utils
```

This searches for:
1. `utils.ms` in the current directory
2. `utils/mod.ms` if the above doesn't exist

The module's globals are collected into a map and assigned to the module name:

```miniscript
mod utils

// Access module members
utils.helper("test")
print utils.VERSION
```

## Module File Example

`utils.ms`:
```miniscript
VERSION = "1.0"

helper = function(msg)
    print "Helper: " + msg
end function
```

After `mod utils`, the variable `utils` is a map `{"VERSION": "1.0", "helper": <function>}`.

## Nested Modules

```miniscript
mod ai          // loads ai.ms or ai/mod.ms
                // internally, ai.ms / ai/mod.ms can load other modules

result = ai.decide(gameState)
```
