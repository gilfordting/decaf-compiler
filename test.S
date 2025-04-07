.data
t0:
	.string "hey there"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 4 variables: [], [], [("x_3", 3)]
	subq $32, %rsp
	# variable locations: args=[], locals=[], arrays=[("x_3", "(%rsp)")]
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t0(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $32, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
