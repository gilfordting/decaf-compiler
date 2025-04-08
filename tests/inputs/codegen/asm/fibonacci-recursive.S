.data
t10:
	.string "recursive: %d\n"
	.align 4

.text
.globl main

fib_recursive:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 12 variables: ["n_7"], ["t1", "t3", "l_8", "r_9", "t5", "t4", "t7", "t6", "t8", "t2"], []
	subq $96, %rsp
	movq %rdi, 80(%rsp)
	# variable locations: args=[("n_7", "80(%rsp)")], locals=[("t1", "(%rsp)"), ("t3", "8(%rsp)"), ("l_8", "16(%rsp)"), ("r_9", "24(%rsp)"), ("t5", "32(%rsp)"), ("t4", "40(%rsp)"), ("t7", "48(%rsp)"), ("t6", "56(%rsp)"), ("t8", "64(%rsp)"), ("t2", "72(%rsp)")], arrays=[]
	# jump to block 3's label
	jmp fib_recursive_3

fib_recursive_3:
	# binary operation result for variable t1
	movq 80(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, (%rsp)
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
	movq 80(%rsp), %rax
	movq $1, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, 72(%rsp)
	je skip_write_1
	movq %rax, 72(%rsp)
	skip_write_1:
	movq 72(%rsp), %rax
	test %rax, %rax
	# jump to block 5's label, for false case
	jnz fib_recursive_5
	# jump to block 4's label, for true case
	jmp fib_recursive_4

fib_recursive_5:
	# binary operation result for variable t5
	movq 80(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 32(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 32(%rsp), %rdi
	call fib_recursive
	movq %rax, 40(%rsp)
	addq $0, %rsp
	movq 40(%rsp), %rax
	movq %rax, 16(%rsp)
	# binary operation result for variable t7
	movq 80(%rsp), %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 48(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 48(%rsp), %rdi
	call fib_recursive
	movq %rax, 56(%rsp)
	addq $0, %rsp
	movq 56(%rsp), %rax
	movq %rax, 24(%rsp)
	# binary operation result for variable t8
	movq 16(%rsp), %rax
	movq 24(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 64(%rsp)
	movq 64(%rsp), %rax
	addq $96, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

fib_recursive_4:
	movq 80(%rsp), %rax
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
	# make space on stack for 4 variables: [], ["n_12", "res_13", "t9"], []
	subq $32, %rsp
	# variable locations: args=[], locals=[("n_12", "(%rsp)"), ("res_13", "8(%rsp)"), ("t9", "16(%rsp)")], arrays=[]
	movq $8, (%rsp)
	movq $0, 8(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq (%rsp), %rdi
	call fib_recursive
	movq %rax, 16(%rsp)
	addq $0, %rsp
	movq 16(%rsp), %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t10(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $32, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
