# Codegen

-   [ ] Improve upon:
    -   [ ] saving caller-saved registers
    -   [ ] callee-saved registers as well
    -   [x] and argument registers
        -   method call bodies (now only pushes argument registers that were actually used)
    -   [ ] reshuffling of registers into argument registers
        -   [ ] for method calls, they are pushed to stack and read from there
        -   [ ] for method call bodies, the values are pushed to stack and read from there
        -   [ ] this is a dependency graph problem - if reg1 contains value and needs to go in reg2, draw an edge reg1 -> reg2. there is an issue if there is a cycle, but this can be broken with a scratch register
    -   [ ] does liveness info help?
-   [x] block layout -- no explicit jumps, just fallthrough to next block right below in assembly. either conditional and True or unconditional. DFS?
-   [x] conditional flags, when encounter an op just check if it matches conditional flags
    -   unfortunately, CSE messes with this
-   [ ] int vs long vs bool for register usage; don't do quadword everywhere
-   [x] arithmetic ops: don't move into scratch registers if unnecessary
    -   kind of? it uses less now?

# Register allocation

-   [ ] better assignment of colors to registers
-   [ ] precoloring?
