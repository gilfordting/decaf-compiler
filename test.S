.data
t6:
	.string "hey there"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 8 variables: [], ["t0", "t1", "t2", "t3", "t4", "t5"], [("x_3", 2)]
	subq $64, %rsp
	# variable locations: args=[], locals=[("t0", "16(%rsp)"), ("t1", "24(%rsp)"), ("t2", "32(%rsp)"), ("t3", "40(%rsp)"), ("t4", "48(%rsp)"), ("t5", "56(%rsp)")], arrays=[("x_3", "(%rsp)")]
	movq $1, %rdi
	# moving base address of x_3 into %rbx
	movq (%rsp), %rbx
	movq (%rbx,%rdi,8), %rax
	movq %rax, 24(%rsp)
	movq 24(%rsp), %rax
	movq %rax, 16(%rsp)
	movq $0, 32(%rsp)
	movq 32(%rsp), %rdi
	# moving base address of x_3 into %rbx, for array write
	movq (%rsp), %rbx
	movq 16(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $3, %rdi
	# moving base address of x_3 into %rbx
	movq (%rsp), %rbx
	movq (%rbx,%rdi,8), %rax
	movq %rax, 48(%rsp)
	movq 48(%rsp), %rax
	movq %rax, 40(%rsp)
	movq $2, 56(%rsp)
	movq 56(%rsp), %rdi
	# moving base address of x_3 into %rbx, for array write
	movq (%rsp), %rbx
	movq 40(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t6(%rip), %rdi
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
