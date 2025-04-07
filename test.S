.data
t3:
	.string "hey there"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 6 variables: [], ["t0", "t1", "t2"], [("x_3", 3)]
	subq $48, %rsp
	# variable locations: args=[], locals=[("t0", "24(%rsp)"), ("t1", "32(%rsp)"), ("t2", "40(%rsp)")], arrays=[("x_3", "(%rsp)")]
	movq $1, %rdi
	# moving base address of x_3 into %rbx
	movq (%rsp), %rbx
	movq (%rbx,%rdi,8), %rax
	movq %rax, 32(%rsp)
	movq 32(%rsp), %rax
	movq %rax, 24(%rsp)
	movq $0, 40(%rsp)
	movq 40(%rsp), %rdi
	# moving base address of x_3 into %rbx, for array write
	movq (%rsp), %rbx
	movq 24(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t3(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $48, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
