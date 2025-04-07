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
	# one dummy variable needed for stack alignment
	# make space on stack for 12 variables
	subq $96, %rsp
	movq $5, 8(%rsp)
	movq $15, 40(%rsp)
	movq 48(%rsp), %rax
	movq %rax, (%rsp)
	movq 56(%rsp), %rax
	movq %rax, 16(%rsp)
	movq 64(%rsp), %rax
	movq %rax, (%rsp)
	movq 72(%rsp), %rax
	movq %rax, 16(%rsp)
	movq 80(%rsp), %rax
	movq %rax, 24(%rsp)
	# save caller-saved registers
	# storing 6 function arguments in registers
	leaq t5(%rip), %rdi
	movq 8(%rsp), %rsi
	movq 40(%rsp), %rdx
	movq (%rsp), %rcx
	movq 16(%rsp), %r8
	movq 24(%rsp), %r9
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $96, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
