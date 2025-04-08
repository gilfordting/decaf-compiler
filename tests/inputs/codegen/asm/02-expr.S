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
	# make space on stack for 8 variables: [], ["e_7", "c_5", "b_4", "g_8", "a_3", "h_9", "d_6", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("e_7", "(%rsp)"), ("c_5", "8(%rsp)"), ("b_4", "16(%rsp)"), ("g_8", "24(%rsp)"), ("a_3", "32(%rsp)"), ("h_9", "40(%rsp)"), ("d_6", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 32(%rsp)
	movq $20, 16(%rsp)
	movq $30, 8(%rsp)
	# binary operation result for variable d_6
	movq 32(%rsp), %rax
	movq 16(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 48(%rsp)
	# binary operation result for variable e_7
	movq 8(%rsp), %rax
	movq $3, %rcx
	imulq %rcx, %rax
	movq %rax, (%rsp)
	# binary operation result for variable t0
	movq 48(%rsp), %rax
	movq (%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq $100, %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 48(%rsp), %rsi
	movq (%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	# 24(%rsp) <- 48(%rsp) divop $16
	movq 48(%rsp), %rax
	cqto
	movq $16, %rcx
	idivq %rcx
	movq %rdx, 24(%rsp)
	# binary operation result for variable h_9
	# 40(%rsp) <- (%rsp) divop $100
	movq (%rsp), %rax
	cqto
	movq $100, %rcx
	idivq %rcx
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 24(%rsp), %rsi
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
