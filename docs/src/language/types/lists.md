# Lists

Lists are ordered, mutable collections.

```miniscript
nums = [1, 2, 3, 4, 5]
mixed = [1, "two", [3, 4], null]
empty = []
```

## Access & Mutation

```miniscript
nums = [10, 20, 30]
print nums[0]     // 10
print nums[-1]    // 30
nums[1] = 99
print nums        // [10, 99, 30]
```

## Slicing

```miniscript
nums = [1, 2, 3, 4, 5]
print nums[1:3]   // [2, 3]
```

## List Methods

```miniscript
nums = [3, 1, 2]
nums.push(4)          // [3, 1, 2, 4]
last = nums.pop       // 4
nums.sort             // [1, 2, 3]
print nums.indexOf(2) // 1
print nums.len        // 3
joined = nums.join(", ")  // "1, 2, 3"
```
