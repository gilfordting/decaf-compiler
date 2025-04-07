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
	# make space on stack for 8 variables: [], ["e_7", "d_6", "c_5", "b_4", "a_3", "g_8", "h_9", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("e_7", "(%rsp)"), ("d_6", "8(%rsp)"), ("c_5", "16(%rsp)"), ("b_4", "24(%rsp)"), ("a_3", "32(%rsp)"), ("g_8", "40(%rsp)"), ("h_9", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 32(%rsp)
	movq $20, 24(%rsp)
	movq $30, 16(%rsp)
	# binary operation result for variable d_6
	movq 32(%rsp), %rax
	movq %rax, 8(%rsp)
	addq 24(%rsp), 8(%rsp)
	# binary operation result for variable e_7
	movq 16(%rsp), %rax
	movq %rax, (%rsp)
	imulq $3, (%rsp)
	# binary operation result for variable t0
	movq 8(%rsp), %rax
	movq %rax, 56(%rsp)
	imulq (%rsp), 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq %rax, (%rsp)
	subq $100, (%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 8(%rsp), %rsi
	movq (%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	movq 8(%rsp), %rax
	cqto
	idivq $16
	movq %rdx, 40(%rsp)
	# binary operation result for variable h_9
	movq (%rsp), %rax
	cqto
	idivq $100
	movq %rax, 48(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 40(%rsp), %rsi
	movq 48(%rsp), %rdx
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
