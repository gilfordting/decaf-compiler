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
	# make space on stack for 8 variables: [], ["c_5", "d_6", "g_8", "a_3", "b_4", "h_9", "e_7", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("c_5", "(%rsp)"), ("d_6", "8(%rsp)"), ("g_8", "16(%rsp)"), ("a_3", "24(%rsp)"), ("b_4", "32(%rsp)"), ("h_9", "40(%rsp)"), ("e_7", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 24(%rsp)
	movq $20, 32(%rsp)
	movq $30, (%rsp)
	# binary operation result for variable d_6
	movq 24(%rsp), %rax
	movq 32(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 8(%rsp)
	# binary operation result for variable e_7
	movq (%rsp), %rax
	movq $3, %rcx
	imulq %rcx, %rax
	movq %rax, 48(%rsp)
	# binary operation result for variable t0
	movq 8(%rsp), %rax
	movq 48(%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq $100, %rcx
	subq %rcx, %rax
	movq %rax, 48(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 8(%rsp), %rsi
	movq 48(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	# 16(%rsp) <- 8(%rsp) divop $16
	movq 8(%rsp), %rax
	cqto
	movq $16, %rcx
	idivq %rcx
	movq %rdx, 16(%rsp)
	# binary operation result for variable h_9
	# 40(%rsp) <- 48(%rsp) divop $100
	movq 48(%rsp), %rax
	cqto
	movq $100, %rcx
	idivq %rcx
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 16(%rsp), %rsi
	movq 40(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $64, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
