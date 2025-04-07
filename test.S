AstProgram {
    imports: [
        AstImport {
            name: "printf",
            location: SourceLocation {
                line: 1,
                column: 8,
            },
        },
    ],
    fields: [],
    methods: [
        AstMethodDef {
            return_type: Void,
            name: "do_print",
            params: [
                AstParam {
                    typ: Int,
                    name: "a",
                    location: SourceLocation {
                        line: 4,
                        column: 19,
                    },
                },
            ],
            body: AstBlock {
                fields: [],
                statements: [
                    MethodCall(
                        AstMethodCall {
                            name: "printf",
                            args: [
                                StringLiteral {
                                    raw_str: "\"Hello Decaf %d\\n\"",
                                    location: SourceLocation {
                                        line: 5,
                                        column: 12,
                                    },
                                },
                                Expression(
                                    Location(
                                        Variable {
                                            name: "a",
                                            location: SourceLocation {
                                                line: 5,
                                                column: 32,
                                            },
                                        },
                                    ),
                                ),
                            ],
                            location: SourceLocation {
                                line: 5,
                                column: 5,
                            },
                        },
                    ),
                ],
                location: SourceLocation {
                    line: 4,
                    column: 21,
                },
            },
            location: SourceLocation {
                line: 4,
                column: 6,
            },
        },
        AstMethodDef {
            return_type: Void,
            name: "main",
            params: [],
            body: AstBlock {
                fields: [],
                statements: [
                    MethodCall(
                        AstMethodCall {
                            name: "do_print",
                            args: [
                                Expression(
                                    Literal(
                                        Int {
                                            raw_str: "10",
                                            location: SourceLocation {
                                                line: 9,
                                                column: 14,
                                            },
                                        },
                                    ),
                                ),
                            ],
                            location: SourceLocation {
                                line: 9,
                                column: 5,
                            },
                        },
                    ),
                ],
                location: SourceLocation {
                    line: 8,
                    column: 13,
                },
            },
            location: SourceLocation {
                line: 8,
                column: 6,
            },
        },
    ],
}
.data
t0:
	.string "Hello Decaf %d\n"
	.align 4

.text
.globl main

do_print:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 2 variables: ["a_3"], [], []
	subq $16, %rsp
	movq %rdi, (%rsp)
	# variable locations: args=[("a_3", "(%rsp)")], locals=[], arrays=[]
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t0(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $16, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq $10, %rdi
	call do_print
	addq $0, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
