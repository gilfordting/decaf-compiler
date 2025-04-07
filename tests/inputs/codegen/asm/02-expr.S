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
	# make space on stack for 8 variables
	subq $64, %rsp
	movq $10, (%rsp)
	movq $20, 8(%rsp)
	movq $30, 40(%rsp)
	# binary operation result for variable d_6
	movq (%rsp), %rax
	movq %rax, 32(%rsp)
	addq 8(%rsp), 32(%rsp)
	# binary operation result for variable e_7
	movq 40(%rsp), %rax
	movq %rax, 16(%rsp)
	imulq $3, 16(%rsp)
	# binary operation result for variable t0
	movq 32(%rsp), %rax
	movq %rax, 56(%rsp)
	imulq 16(%rsp), 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq %rax, 16(%rsp)
	subq $100, 16(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 32(%rsp), %rsi
	movq 16(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
	movq 32(%rsp), %rax
	cqto
	idivq $16
	movq %rdx, 48(%rsp)
	# binary operation result for variable h_9
	movq 16(%rsp), %rax
	cqto
	idivq $100
	movq %rax, 24(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 48(%rsp), %rsi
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
