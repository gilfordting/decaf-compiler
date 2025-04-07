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
	# Allocating dummy variable because pre call ritual changes stack
	# one dummy variable needed for stack alignment
	# make space on stack for 8 variables: ["a_3", "b_4", "c_5", "d_6", "g_7", "h_8", "i_9"], [], []
	subq $64, %rsp
	movq %rdi, (%rsp)
	movq %rsi, 8(%rsp)
	movq %rdx, 16(%rsp)
	movq %rcx, 24(%rsp)
	movq %r8, 32(%rsp)
	movq %r9, 40(%rsp)
	movq 88(%rsp), %rax
	movq %rax, 48(%rsp)
	# variable locations: args=[("a_3", "(%rsp)"), ("b_4", "8(%rsp)"), ("c_5", "16(%rsp)"), ("d_6", "24(%rsp)"), ("g_7", "32(%rsp)"), ("h_8", "40(%rsp)"), ("i_9", "48(%rsp)")], locals=[], arrays=[]
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t0(%rip), %rdi
	movq 48(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $64, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
	# Deallocating another dummy variable because of what `call` did to stack
	# Deallocating another variable group of size 1

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# save caller-saved registers
	# storing 6 function arguments in registers
	movq $10, %rdi
	movq $1, %rsi
	movq $20, %rdx
	movq $0, %rcx
	movq $30, %r8
	movq $1, %r9
	# storing 1 function arguments on stack
	pushq $40
	pushq $0
	call do_print
	# Allocating dummy variable because `call` changes stack
	addq $16, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
