.data
t1:
	.string "%d %d\n"
	.align 4
t2:
	.string "%d %d\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# make space on stack for 8 variables: [], ["c_5", "a_3", "e_7", "b_4", "d_6", "g_8", "h_9", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("c_5", "(%rsp)"), ("a_3", "8(%rsp)"), ("e_7", "16(%rsp)"), ("b_4", "24(%rsp)"), ("d_6", "32(%rsp)"), ("g_8", "40(%rsp)"), ("h_9", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 8(%rsp)
	movq $20, 24(%rsp)
	movq $30, (%rsp)
	# binary operation result for variable d_6
	movq 8(%rsp), %rax
	movq 24(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 32(%rsp)
	# binary operation result for variable e_7
	movq (%rsp), %rax
	movq $3, %rcx
	imulq %rcx, %rax
	movq %rax, 16(%rsp)
	# binary operation result for variable t0
	movq 32(%rsp), %rax
	movq 16(%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq $100, %rcx
	subq %rcx, %rax
	movq %rax, 16(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 32(%rsp), %rsi
	movq 16(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable g_8
	movq 40(%rsp), %rax
	cqto
	movq $16, %rcx
	idivq %rcx
	movq %rdx, 48(%rsp)
	# binary operation result for variable h_9
	movq 24(%rsp), %rax
	cqto
	movq $100, %rcx
	idivq %rcx
	movq %rax, 56(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 48(%rsp), %rsi
	movq 56(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $16, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 8
