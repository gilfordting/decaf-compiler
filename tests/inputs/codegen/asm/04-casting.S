.data
t5:
	.string "%d %ld %d %ld\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# one dummy variable needed for stack alignment
	# make space on stack for 12 variables: [], ["a_3", "e_7", "c_5", "d_6", "b_4", "f_8", "t0", "t1", "t2", "t3", "t4"], []
	subq $96, %rsp
	# variable locations: args=[], locals=[("a_3", "(%rsp)"), ("e_7", "8(%rsp)"), ("c_5", "16(%rsp)"), ("d_6", "24(%rsp)"), ("b_4", "32(%rsp)"), ("f_8", "40(%rsp)"), ("t0", "48(%rsp)"), ("t1", "56(%rsp)"), ("t2", "64(%rsp)"), ("t3", "72(%rsp)"), ("t4", "80(%rsp)")], arrays=[]
	movq $5, (%rsp)
	movq $15, 32(%rsp)
	movq 48(%rsp), %rax
	movq %rax, 16(%rsp)
	movq 56(%rsp), %rax
	movq %rax, 24(%rsp)
	movq 64(%rsp), %rax
	movq %rax, 16(%rsp)
	movq 72(%rsp), %rax
	movq %rax, 24(%rsp)
	movq 80(%rsp), %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 6 function arguments in registers
	leaq t5(%rip), %rdi
	movq (%rsp), %rsi
	movq 32(%rsp), %rdx
	movq 16(%rsp), %rcx
	movq 24(%rsp), %r8
	movq 8(%rsp), %r9
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $96, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
