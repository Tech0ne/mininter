# Functions

Functions are first-class values in MiniScript — they can be stored in variables, passed as arguments, and returned from other functions.

```miniscript
greet = function(name)
    return "Hello, " + name + "!"
end function

print greet("World")

multiply_by = function(number)
    return function(argument)
        return argument * number
    end function
end function

double = multiply_by 2
triple = multiply_by 3

print double(2) // 4
print triple(2) // 6
```
