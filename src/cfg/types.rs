pub struct CfgForLoop {
    // do initial assignment
    // condition check
    // T: loop body, then variable update --> edge pointing back to condition check
    // F: exit
}

pub struct CfgWhileLoop {
    // condition check
    // T: loop body  --> edge pointing back to condition check
    // F: exit
}

pub struct CfgIfElse {
    // condition check
    // T: if block --> exit
    // F: else block (if exists) -> exit
}

// reuse for main method (entrypoint)
pub struct CfgMethodCall {
    // param-arg mappings
    // block of method
}

pub struct CfgBlock {
    // sequence of statements
    // assignments, method calls, if else, for/while loops, returns, breaks, continues
    // returns are fine -- just go straight to exit block
    // breaks, and continues will be annoying for control flow
    // keep track of loop level? as well as a pointer/identifier for the corresponding exit block/loop entry point
}
