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
	# make space on stack for 8 variables: [], ["d_6", "e_7", "g_8", "h_9", "b_4", "c_5", "a_3", "t0"], []
	subq $64, %rsp
	movq $10, 48(%rsp)
	movq $20, 32(%rsp)
	movq $30, 40(%rsp)
	# binary operation result for variable d_6
	movq 48(%rsp), %rax
	movq %rax, (%rsp)
	addq 32(%rsp), (%rsp)
	# binary operation result for variable e_7
	movq 40(%rsp), %rax
	movq %rax, 8(%rsp)
	imulq $3, 8(%rsp)
	# binary operation result for variable t0
	movq (%rsp), %rax
	movq %rax, 56(%rsp)
	imulq 8(%rsp), 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq %rax, 8(%rsp)
	subq $100, 8(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq (%rsp), %rsi
	movq 8(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	movq (%rsp), %rax
	cqto
	idivq $16
	movq %rdx, 16(%rsp)
	# binary operation result for variable h_9
	movq 8(%rsp), %rax
	cqto
	idivq $100
	movq %rax, 24(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 16(%rsp), %rsi
	movq 24(%rsp), %rdx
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
