.data
base_cases_5:
	.zero 16
	.align 4
t15:
	.string "recursive: %d\n"
	.align 4

.text
.globl main

fib_recursive:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 12 variables: ["n_8"], ["t1", "t3", "t4", "l_9", "r_10", "t6", "t5", "t8", "t7", "t9", "t2"], []
	subq $96, %rsp
	movq %rdi, 88(%rsp)
	# variable locations: args=[("n_8", "88(%rsp)")], locals=[("t1", "(%rsp)"), ("t3", "8(%rsp)"), ("t4", "16(%rsp)"), ("l_9", "24(%rsp)"), ("r_10", "32(%rsp)"), ("t6", "40(%rsp)"), ("t5", "48(%rsp)"), ("t8", "56(%rsp)"), ("t7", "64(%rsp)"), ("t9", "72(%rsp)"), ("t2", "80(%rsp)")], arrays=[]
	# jump to block 3's label
	jmp fib_recursive_3

fib_recursive_3:
	# binary operation result for variable t1
	movq 88(%rsp), %rax
	movq $0, %rcx
	test %rax, %rcx
	movq $1, %rax
	cmove %rax, %rcx
	je skip_write_0
	movq %rax, (%rsp)
	skip_write_0:
	movq (%rsp), %rax
	test %rax, %rax
	# jump to block 7's label, for false case
	jnz fib_recursive_7
	# jump to block 4's label, for true case
	jmp fib_recursive_4

fib_recursive_7:
	# binary operation result for variable t2
	movq 88(%rsp), %rax
	movq $1, %rcx
	test %rax, %rcx
	movq $1, %rax
	cmove %rax, %rcx
	je skip_write_1
	movq %rax, 80(%rsp)
	skip_write_1:
	movq 80(%rsp), %rax
	test %rax, %rax
	# jump to block 5's label, for false case
	jnz fib_recursive_5
	# jump to block 4's label, for true case
	jmp fib_recursive_4

fib_recursive_5:
	# binary operation result for variable t6
	movq 88(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 40(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 40(%rsp), %rdi
	call fib_recursive
	movq %rax, 48(%rsp)
	addq $0, %rsp
	movq 48(%rsp), %rax
	movq %rax, 24(%rsp)
	# binary operation result for variable t8
	movq 88(%rsp), %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 56(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 56(%rsp), %rdi
	call fib_recursive
	movq %rax, 64(%rsp)
	addq $0, %rsp
	movq 64(%rsp), %rax
	movq %rax, 32(%rsp)
	# binary operation result for variable t9
	movq 24(%rsp), %rax
	movq 32(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 72(%rsp)
	movq 72(%rsp), %rax
	addq $96, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

fib_recursive_4:
	movq 88(%rsp), %rdi
	movq base_cases_5(,%rdi,8), %rax
	movq %rax, 16(%rsp)
	movq 16(%rsp), %rax
	movq %rax, 8(%rsp)
	movq 8(%rsp), %rax
	addq $96, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 8 variables: [], ["n_13", "res_14", "t10", "t11", "t12", "t13", "t14"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("n_13", "(%rsp)"), ("res_14", "8(%rsp)"), ("t10", "16(%rsp)"), ("t11", "24(%rsp)"), ("t12", "32(%rsp)"), ("t13", "40(%rsp)"), ("t14", "48(%rsp)")], arrays=[]
	movq $8, (%rsp)
	movq $0, 8(%rsp)
	movq $0, 16(%rsp)
	movq $0, 24(%rsp)
	movq 24(%rsp), %rdi
	movq 16(%rsp), %rax
	movq %rax, base_cases_5(,%rdi,8)
	movq $1, 32(%rsp)
	movq $1, 40(%rsp)
	movq 40(%rsp), %rdi
	movq 32(%rsp), %rax
	movq %rax, base_cases_5(,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq (%rsp), %rdi
	call fib_recursive
	movq %rax, 48(%rsp)
	addq $0, %rsp
	movq 48(%rsp), %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t15(%rip), %rdi
	movq 8(%rsp), %rsi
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
