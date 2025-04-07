.data
t10:
	.string "Hello Decaf\n"
	.align 4

.text
.globl main

do_print:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 16 variables
	subq $128, %rsp
	movq $1, 40(%rsp)
	movq $0, 48(%rsp)
	movq 48(%rsp), %rdi
	movq 40(%rsp), %rax
	movq %rax, a_3(,%rdi,8)
	movq $2, 56(%rsp)
	movq $1, 64(%rsp)
	movq 64(%rsp), %rdi
	movq 56(%rsp), %rax
	movq %rax, a_3(,%rdi,8)
	movq $3, 72(%rsp)
	movq $2, 80(%rsp)
	movq 80(%rsp), %rdi
	movq 72(%rsp), %rax
	movq %rax, a_3(,%rdi,8)
	movq $4, 88(%rsp)
	movq $3, 96(%rsp)
	movq 96(%rsp), %rdi
	movq 88(%rsp), %rax
	movq %rax, a_3(,%rdi,8)
	movq $5, 104(%rsp)
	movq $4, 112(%rsp)
	movq 112(%rsp), %rdi
	movq 104(%rsp), %rax
	movq %rax, a_3(,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t10(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $128, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# save caller-saved registers
	call do_print
	addq $0, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
