# Anonymous Functions

Functions can be defined inline without a name:

```miniscript
nums = [3, 1, 4, 1, 5]
nums.sort(function(a, b)
    return a - b
end function)
```
