# Codegen

-   [ ] Improve upon:
    -   [ ] saving caller-saved registers
    -   [ ] callee-saved registers as well
    -   [ ] and argument registers
    -   [ ] does liveness info help?
-   [ ] block layout -- no explicit jumps, just fallthrough to next block right below in assembly. either conditional and True or unconditional. DFS?
-   [ ] conditional flags, when encounter an op just check if it matches conditional
-   [ ] int vs long vs bool for register usage; don't do quadword everywhere
-   [ ] arithmetic ops: don't move into scratch registers if unnecessary

# Register allocation

-   [ ] better assignment of colors to registers
-   [ ] precoloring?
