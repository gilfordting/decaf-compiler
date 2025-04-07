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
	# Allocating dummy variable because pre call ritual changes stack
	# make space on stack for 8 variables: [], ["g_8", "c_5", "h_9", "d_6", "e_7", "a_3", "b_4", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("g_8", "(%rsp)"), ("c_5", "8(%rsp)"), ("h_9", "16(%rsp)"), ("d_6", "24(%rsp)"), ("e_7", "32(%rsp)"), ("a_3", "40(%rsp)"), ("b_4", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 40(%rsp)
	movq $20, 48(%rsp)
	movq $30, 8(%rsp)
	# binary operation result for variable d_6
	movq 40(%rsp), %rax
	movq %rax, 24(%rsp)
	addq 48(%rsp), 24(%rsp)
	# binary operation result for variable e_7
	movq 8(%rsp), %rax
	movq %rax, 32(%rsp)
	imulq $3, 32(%rsp)
	# binary operation result for variable t0
	movq 24(%rsp), %rax
	movq %rax, 56(%rsp)
	imulq 32(%rsp), 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq %rax, 32(%rsp)
	subq $100, 32(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 24(%rsp), %rsi
	movq 32(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable g_8
	movq 32(%rsp), %rax
	cqto
	idivq $16
	movq %rdx, 8(%rsp)
	# binary operation result for variable h_9
	movq 40(%rsp), %rax
	cqto
	idivq $100
	movq %rax, 24(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 8(%rsp), %rsi
	movq 24(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $16, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating two dummy variables because post call ritual changes stack
	# Deallocating two variable groups of size 8 and 0
