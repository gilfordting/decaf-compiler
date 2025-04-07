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
