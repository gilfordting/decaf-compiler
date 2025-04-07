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
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $16, %rsp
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
	# storing 1 function arguments in registers
	movq $10, %rdi
	call do_print
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
