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
	# make space on stack for 8 variables: [], ["a_3", "c_5", "h_9", "d_6", "b_4", "e_7", "g_8", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("a_3", "(%rsp)"), ("c_5", "8(%rsp)"), ("h_9", "16(%rsp)"), ("d_6", "24(%rsp)"), ("b_4", "32(%rsp)"), ("e_7", "40(%rsp)"), ("g_8", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, (%rsp)
	movq $20, 32(%rsp)
	movq $30, 8(%rsp)
	# binary operation result for variable d_6
	movq (%rsp), %rax
	movq 32(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 24(%rsp)
	# binary operation result for variable e_7
	movq 8(%rsp), %rax
	movq $3, %rcx
	imulq %rcx, %rax
	movq %rax, 40(%rsp)
	# binary operation result for variable t0
	movq 24(%rsp), %rax
	movq 40(%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq $100, %rcx
	subq %rcx, %rax
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 24(%rsp), %rsi
	movq 40(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	# 48(%rsp) <- 24(%rsp) divop $16
	movq 24(%rsp), %rax
	cqto
	movq $16, %rcx
	idivq %rcx
	movq %rdx, 48(%rsp)
	# binary operation result for variable h_9
	# 16(%rsp) <- 40(%rsp) divop $100
	movq 40(%rsp), %rax
	cqto
	movq $100, %rcx
	idivq %rcx
	movq %rax, 16(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 48(%rsp), %rsi
	movq 16(%rsp), %rdx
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
