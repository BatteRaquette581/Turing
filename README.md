# Turing

A simple C-like imperative and procedural programming language designed to compile to ZASM (assembly for a game named ZINCBox).

## Installing/running Turing

### Prebuilt binaries

Prebuilt binaries are available on GitHub, in the Releases section (only on Windows for now, cross-compiling is a pain in the ass).
You can optionally put them in your PATH (so it's available in the terminal everywhere), or directly put the executable in the folder of your project and use it there.

If you are not on Windows, then your best bet is to follow the other way listed right under.

### By cloning the repository

If prebuilt binairies for your platform don't yet exist, try this method instead.
For this method, you must have Rust and Cargo installed using Rustup.

Clone into the repository using git, and go inside the repository:
```shell
git clone https://github.com/BatteRaquette581/Turing.git
cd Turing
```

Install the needed dependencies for the project, and simply run the project:
```shell
cargo update
cargo run -- <your Turing arguments>
```

You can also compile a binary from source, using `cargo build`:
```shell
# --release is recommended for best performance, and thus faster build times
cargo build --target <your target> --release
```

## Overview of the CLI

All CLI parameters are described in the help section, using `<your turing executable> --help` or `<your turing executable> --h`.

## Learning the language

### Prerequisites

Even though this project helps a lot with developing an application for ZINCBox, this is not a magic solution for everything, and even then, you will need a good understanding of the underlying Assembly language.
This programming language is just made to assist you with features like variables, control flow, procedures, for the most part that doesn't need Assembly to do the heavy-lifting.

Of course, you will need to understand the base concepts of programming for this language (variables, operations, control flow, procedures, pointers, etc.).

### Your first program!

Here is a sample program that shows you many of the basics (available in examples/collatz.turing):
```
proc main() {
    i16 n = 3;
    while n > 1 {
        /* output current n to the stack */
        asm "load {n}, O";

        /* this is prone to overflowing, but this is just an example */
        if n & 1 == 0 {
            /* note: bit shifting once to the right would be more efficient
            than this, this is quite inefficient, but kept for readability */
            n = n // 2;
        } else {
            n = 1 + n * 3;
        }
    }
}
```

You might recognize the purpose of this program, but if you don't, let me introduce to something known as the Collatz conjecture.
Simply take any positive whole number, if it's even, divide it by 2, but if it's odd, multiply it by 3 and add 1. Chances are: you will eventually hit 1 (3*1 + 1 = 4, which falls back to 1 since 4/2 = 2, 2/2 = 1). It is not proven that all positive whole numbers always eventually hit 1, but an ungodly amount of numbers have been tried, and so far, they all work.

Anyways, this program simulates the progression of a n chosen at the start, by outputting every step of n in the output register O.

Let's break this down:
- `proc main() {` Similarly to C/C++, the code starts running into the main function (the `proc` keyword is described later in "Procedures, and includes"), which takes no parameters.
- `i16 n = 3;` We declare a new variable n with datatype `i16` (16-bit integer, the only datatype that exists yet), with value 3 (our sample start value, feel free to change this by some other whole positive number).
- `while n > 1 {` We start an unbounded loop: the code in the braces will keep running until the `n > 1` condition is false. (note that you do not need to put parentheses around the condition unlike C/C++)
- `asm "load {n}, O";` Turing allows you to directly embed Assembly into your program. It's simply done with the `asm` keyword, and a string with your Assembly. Notice that you can actually directly load variables from your Turing program, using braces and putting your variable's name between them. **Be careful though:** `{n}` doesn't correspond to the value of `n`, but rather its address in memory. For example, if `n` is equal to `42`, but lives at `16384`, `asm "mov {n}, O";` will put 16384 in the register O, and not 42, which is why we use the load instruction to load from memory. ***Very important note: do not overwrite the A register, it's reserved for the language to function properly. If you absolutely have to use it, properly make a backup of the register A, and restore A's value after your operation.***
- `if n & 1 == 0 {` Just like while loops, we do not need to put parentheses around the condition. Checking if `n & 1 == 0` simply means checking the parity bit, since it being `1` means `n` is odd, and if it is equal to `0`, it must be even.
- `n = n // 2;` This is executed when `n` is even, this simply does the floor division of `n` by `2` (**note:** Turing does not have a division operator, only a floor division operator, but it's fine here since n is odd, `n / 2` would indeed be an integer too), which is the step described earlier where an even integer must be divided by 2. Bit shifting `n` by `1` bit to the right would also work with `n = n >> 1;`, but this is less readable (although a lot more performant!).
- `} else {` This is executed when `n` is odd, since Turing executes the `else` code when the condition given with `if` is `false` (**note**: `true` and `false` are keywords that can be used in Turing, but they just equate to `1` and `0` respectively).
- `n = 1 + n * 3;` Since `n` is odd, we must multiply by 3, and add 1, which is what we do.

### Procedures, pointers, and includes

Suppose we are in the current working directory `Turing`, and we have two files at:

`Turing/examples/include.turing`:
```
/* notice that you don't include the .turing file extension */
include "examples/include_module";

proc main() {
    i16 test = 8;
    call foo(#test);
    asm `load {test}, D`;
}
```

`Turing/examples/include_module.turing`:
```
proc foo(i16 p_test) {
    /* huge foot note: we store in C, because
    our next asm statement has 1 variable
    embedded into it, and its value will occupy
    B (having 2 arguments will occupy B and C,
    3 arguments (maximum) will occupy B, C, and D) */
    asm "load {p_test}, C";
    asm "load C, O";
    asm "add O, 1, D";
    asm "save C, D";
}
```

We can observe that while we're running `Turing/examples/include.turing`, we're actually importing another file to use its functions, with an `include`, and the relative path to the current working directory of the needed file (***note: do not put a .turing file extension with the path***).

Second thing we can see in `Turing/examples/include_module.turing`, is that we created a function of our own, called `foo`, with 1 `i16` parameter called `p_test`. The `p_` at the start of the parameter's name is actually Hungarian notation (a nowadays mostly archaic way of naming variables, but was essential when pretty much everything was represented as an integer, just like in our case), that stands for a pointer.

Third thing we can notice is a `call` statement, with a `call` keyword, and then the function name, and our arguments in parentheses seperated by commas (just like how we would seperate parameters when defining a function by commas).

***A very important thing to note*** is that Turing does not support return types (as of now, at least), but we can still return values, by having a pointer parameter, and writing to that address.

We can use this method by passing a pointer to the `p_test` parameter (hence why we used Hungarian notation for this parameter, since Turing doesn't have pointer types), and we simply get the address of a variable with the `#` "address of" operator (equivalent to `&` from C/C++), which gives a pointer to `a` (e.g if we have a variable `a` living at the address `16384`, `#a` will give the value `16384`).

A `test` variable has its value set to `8`, before calling `foo` with a pointer to `test`. However, directly embedding `{foo}` into the Assembly will neither give us the value of `test`, neither a pointer to `test`, but a pointer to a pointer to `test`, since embedding a variable into Assembly doesn't give a value but an address. (`test` in an `i16`, `p_test` is a pointer to an `i16` (`i16*` in C/C++), and embedding it in Assembly makes it a pointer to that value (`i16**` in C/C++)). We then need to `load` the `i16**` into an `i16*`, before loading that `i16*` with yet another `load` to get our original `i16` value. We are putting this value into the output register O, adding `1` to it and putting it in D, and effectively returning by saving our incremented value in D to a `i16*` value stored in C (remember, `save` in assembly takes its first argument as a pointer to a value).

After this `call`, we output our incremented value of `test` to the register D. This means that `foo` outputted the value of `test` being `8` to the register O, and incremented it before `main` putting the new value `8 + 1 = 9` to D.

### Learning more

With all of this in mind, you have pretty much discovered all of the basics of the Turing language! You now should be knowledgeable enough to pretty much do anything in Turing, except for some advanced topics mentioned in the `docs` folder. Enjoy, and feel free to contribute or open an issue to this on GitHub!

## License

This project is licensed under the LGPL 3.0 license, see COPYING for more information.
