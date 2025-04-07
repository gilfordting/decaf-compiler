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
	# one dummy variable needed for stack alignment
	# make space on stack for 6 variables: [], ["t0", "t1", "t2"], [("x_3", 2)]
	subq $48, %rsp
	# variable locations: args=[], locals=[("t0", "16(%rsp)"), ("t1", "24(%rsp)"), ("t2", "32(%rsp)")], arrays=[("x_3", "(%rsp)")]
	movq $0, %rdi
	# moving base stack location of x_3 into %rbx, for array read
	movq %rsp, %rbx
	movq (%rbx,%rdi,8), %rax
	movq %rax, 24(%rsp)
	movq 24(%rsp), %rax
	movq %rax, 16(%rsp)
	movq $0, 32(%rsp)
	movq 32(%rsp), %rdi
	# moving base stack location of x_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 16(%rsp), %rax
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
