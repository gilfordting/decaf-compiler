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
	# make space on stack for 12 variables: [], ["f_8", "b_4", "a_3", "d_6", "c_5", "e_7", "t0", "t1", "t2", "t3", "t4"], []
	subq $96, %rsp
	# variable locations: args=[], locals=[("f_8", "(%rsp)"), ("b_4", "8(%rsp)"), ("a_3", "16(%rsp)"), ("d_6", "24(%rsp)"), ("c_5", "32(%rsp)"), ("e_7", "40(%rsp)"), ("t0", "48(%rsp)"), ("t1", "56(%rsp)"), ("t2", "64(%rsp)"), ("t3", "72(%rsp)"), ("t4", "80(%rsp)")], arrays=[]
	movq $5, 16(%rsp)
	movq $15, 8(%rsp)
	movq $25, 48(%rsp)
	movq 48(%rsp), %rax
	movq %rax, 32(%rsp)
	movq $35, 56(%rsp)
	movq 56(%rsp), %rax
	movq %rax, 24(%rsp)
	movq 32(%rsp), %rax
	movq %rax, 64(%rsp)
	movq 64(%rsp), %rax
	movq %rax, 32(%rsp)
	movq 24(%rsp), %rax
	movq %rax, 72(%rsp)
	movq 72(%rsp), %rax
	movq %rax, 24(%rsp)
	movq 24(%rsp), %rax
	movq %rax, 80(%rsp)
	movq 80(%rsp), %rax
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 6 function arguments in registers
	leaq t5(%rip), %rdi
	movq 16(%rsp), %rsi
	movq 8(%rsp), %rdx
	movq 32(%rsp), %rcx
	movq 24(%rsp), %r8
	movq 40(%rsp), %r9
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
