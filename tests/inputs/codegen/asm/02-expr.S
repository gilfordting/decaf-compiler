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
<<<<<<< HEAD
	# Allocating dummy variable because pre call ritual changes stack
	# make space on stack for 8 variables: [], ["b_4", "d_6", "e_7", "g_8", "a_3", "h_9", "c_5", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("b_4", "(%rsp)"), ("d_6", "8(%rsp)"), ("e_7", "16(%rsp)"), ("g_8", "24(%rsp)"), ("a_3", "32(%rsp)"), ("h_9", "40(%rsp)"), ("c_5", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 32(%rsp)
	movq $20, (%rsp)
	movq $30, 48(%rsp)
	# binary operation result for variable d_6
	movq 32(%rsp), %rax
	movq %rax, 8(%rsp)
	addq (%rsp), 8(%rsp)
	# binary operation result for variable e_7
	movq 48(%rsp), %rax
	movq %rax, 16(%rsp)
	imulq $3, 16(%rsp)
	# binary operation result for variable t0
	movq 8(%rsp), %rax
	movq %rax, 56(%rsp)
	imulq 16(%rsp), 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq %rax, 16(%rsp)
	subq $100, 16(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 8(%rsp), %rsi
=======
	# make space on stack for 8 variables: [], ["c_5", "a_3", "e_7", "b_4", "g_8", "h_9", "d_6", "t0"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("c_5", "(%rsp)"), ("a_3", "8(%rsp)"), ("e_7", "16(%rsp)"), ("b_4", "24(%rsp)"), ("g_8", "32(%rsp)"), ("h_9", "40(%rsp)"), ("d_6", "48(%rsp)"), ("t0", "56(%rsp)")], arrays=[]
	movq $10, 8(%rsp)
	movq $20, 24(%rsp)
	movq $30, (%rsp)
	# binary operation result for variable d_6
	movq 8(%rsp), %rax
	movq 24(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 48(%rsp)
	# binary operation result for variable e_7
	movq (%rsp), %rax
	movq $3, %rcx
	imulq %rcx, %rax
	movq %rax, 16(%rsp)
	# binary operation result for variable t0
	movq 48(%rsp), %rax
	movq 16(%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable e_7
	movq 56(%rsp), %rax
	movq $100, %rcx
	subq %rcx, %rax
	movq %rax, 16(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 48(%rsp), %rsi
>>>>>>> 001df5a21ddccbc062738c8593e7f187ff0c81d2
	movq 16(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable g_8
<<<<<<< HEAD
	movq 16(%rsp), %rax
	cqto
	idivq $16
	movq %rdx, 32(%rsp)
	# binary operation result for variable h_9
	movq 24(%rsp), %rax
=======
	# 32(%rsp) <- 48(%rsp) divop $16
	movq 48(%rsp), %rax
	cqto
	movq $16, %rcx
	idivq %rcx
	movq %rdx, 32(%rsp)
	# binary operation result for variable h_9
	# 40(%rsp) <- 16(%rsp) divop $100
	movq 16(%rsp), %rax
>>>>>>> 001df5a21ddccbc062738c8593e7f187ff0c81d2
	cqto
	movq $100, %rcx
	idivq %rcx
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t2(%rip), %rdi
	movq 32(%rsp), %rsi
<<<<<<< HEAD
	movq 48(%rsp), %rdx
=======
	movq 40(%rsp), %rdx
>>>>>>> 001df5a21ddccbc062738c8593e7f187ff0c81d2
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
