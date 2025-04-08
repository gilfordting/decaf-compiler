.data
memoization_5:
	.zero 800
	.align 4
is_memoized_6:
	.zero 800
	.align 4
t28:
	.string "recursive: %d\n"
	.align 4
t30:
	.string "memoized: %d\n"
	.align 4
t32:
	.string "iterative: %d\n"
	.align 4

.text
.globl main

fib_recursive:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 12 variables: ["n_9"], ["t1", "t3", "l_10", "r_11", "t5", "t4", "t7", "t6", "t8", "t2"], []
	subq $96, %rsp
	movq %rdi, 80(%rsp)
	# variable locations: args=[("n_9", "80(%rsp)")], locals=[("t1", "(%rsp)"), ("t3", "8(%rsp)"), ("l_10", "16(%rsp)"), ("r_11", "24(%rsp)"), ("t5", "32(%rsp)"), ("t4", "40(%rsp)"), ("t7", "48(%rsp)"), ("t6", "56(%rsp)"), ("t8", "64(%rsp)"), ("t2", "72(%rsp)")], arrays=[]
	# jump to block 3's label
	jmp fib_recursive_3

fib_recursive_3:
	# binary operation result for variable t1
	movq 80(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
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
	movq 80(%rsp), %rax
	movq $1, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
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

fib_memoized:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 20 variables: ["n_14"], ["t9", "t10", "t11", "t12", "res_15", "t14", "l_16", "r_17", "t17", "t16", "t19", "t18", "t20", "t21", "t22", "t23", "t24", "t15"], []
	# make space on stack for 20 variables: ["n_14"], ["t9", "t10", "t11", "t12", "res_15", "t14", "l_16", "r_17", "t17", "t16", "t19", "t18", "t20", "t21", "t22", "t23", "t24", "t15"], []
	subq $160, %rsp
	movq %rdi, 144(%rsp)
	# variable locations: args=[("n_14", "144(%rsp)")], locals=[("t9", "(%rsp)"), ("t10", "8(%rsp)"), ("t11", "16(%rsp)"), ("t12", "24(%rsp)"), ("res_15", "32(%rsp)"), ("t14", "40(%rsp)"), ("l_16", "48(%rsp)"), ("r_17", "56(%rsp)"), ("t17", "64(%rsp)"), ("t16", "72(%rsp)"), ("t19", "80(%rsp)"), ("t18", "88(%rsp)"), ("t20", "96(%rsp)"), ("t21", "104(%rsp)"), ("t22", "112(%rsp)"), ("t23", "120(%rsp)"), ("t24", "128(%rsp)"), ("t15", "136(%rsp)")], arrays=[]
	# variable locations: args=[("n_14", "144(%rsp)")], locals=[("t9", "(%rsp)"), ("t10", "8(%rsp)"), ("t11", "16(%rsp)"), ("t12", "24(%rsp)"), ("res_15", "32(%rsp)"), ("t14", "40(%rsp)"), ("l_16", "48(%rsp)"), ("r_17", "56(%rsp)"), ("t17", "64(%rsp)"), ("t16", "72(%rsp)"), ("t19", "80(%rsp)"), ("t18", "88(%rsp)"), ("t20", "96(%rsp)"), ("t21", "104(%rsp)"), ("t22", "112(%rsp)"), ("t23", "120(%rsp)"), ("t24", "128(%rsp)"), ("t15", "136(%rsp)")], arrays=[]
	# jump to block 9's label
	jmp fib_memoized_9

fib_memoized_9:
	movq 144(%rsp), %rdi
	movq is_memoized_6(,%rdi,8), %rax
	movq %rax, 8(%rsp)
	movq 8(%rsp), %rax
	movq %rax, (%rsp)
	movq (%rsp), %rax
	test %rax, %rax
	# jump to block 11's label, for false case
	jnz fib_memoized_11
	# jump to block 10's label, for true case
	jmp fib_memoized_10

fib_memoized_11:
	# jump to block 13's label
	jmp fib_memoized_13

fib_memoized_13:
	# binary operation result for variable t14
	movq 144(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	je skip_write_2
	movq %rax, 40(%rsp)
	skip_write_2:
	movq 40(%rsp), %rax
	test %rax, %rax
	# jump to block 17's label, for false case
	jnz fib_memoized_17
	# jump to block 14's label, for true case
	jmp fib_memoized_14

fib_memoized_17:
	# binary operation result for variable t15
	movq 144(%rsp), %rax
	movq $1, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	je skip_write_3
	movq %rax, 136(%rsp)
	skip_write_3:
	movq 136(%rsp), %rax
	test %rax, %rax
	# jump to block 15's label, for false case
	jnz fib_memoized_15
	# jump to block 14's label, for true case
	jmp fib_memoized_14

fib_memoized_15:
	# binary operation result for variable t17
	movq 144(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 64(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 64(%rsp), %rdi
	call fib_memoized
	movq %rax, 72(%rsp)
	addq $0, %rsp
	movq 72(%rsp), %rax
	movq %rax, 48(%rsp)
	movq %rax, 48(%rsp)
	# binary operation result for variable t19
	movq 144(%rsp), %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 80(%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 80(%rsp), %rdi
	call fib_memoized
	movq %rax, 88(%rsp)
	addq $0, %rsp
	movq 88(%rsp), %rax
	movq %rax, 56(%rsp)
	movq %rax, 56(%rsp)
	# binary operation result for variable res_15
	movq 48(%rsp), %rax
	movq 56(%rsp), %rcx
	movq 48(%rsp), %rax
	movq 56(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 32(%rsp)
	# jump to block 16's label
	jmp fib_memoized_16

fib_memoized_16:
	movq 32(%rsp), %rax
	movq %rax, 96(%rsp)
	movq 144(%rsp), %rax
	movq %rax, 104(%rsp)
	movq 104(%rsp), %rdi
	movq 96(%rsp), %rax
	movq %rax, memoization_5(,%rdi,8)
	movq $1, 112(%rsp)
	movq 144(%rsp), %rax
	movq %rax, 120(%rsp)
	movq 120(%rsp), %rdi
	movq 112(%rsp), %rax
	movq %rax, is_memoized_6(,%rdi,8)
	movq 32(%rsp), %rax
	movq %rax, 128(%rsp)
	movq 128(%rsp), %rax
	addq $160, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

fib_memoized_14:
	movq 144(%rsp), %rax
	movq %rax, 32(%rsp)
	# jump to block 16's label
	jmp fib_memoized_16

fib_memoized_10:
	movq 144(%rsp), %rdi
	movq memoization_5(,%rdi,8), %rax
	movq %rax, 24(%rsp)
	movq 24(%rsp), %rax
	movq %rax, 16(%rsp)
	movq 16(%rsp), %rax
	addq $160, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

fib_iterative:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 8 variables: ["n_20"], ["b_22", "i_23", "a_21", "t25", "c_24", "t26"], []
	subq $64, %rsp
	movq %rdi, 48(%rsp)
	# variable locations: args=[("n_20", "48(%rsp)")], locals=[("b_22", "(%rsp)"), ("i_23", "8(%rsp)"), ("a_21", "16(%rsp)"), ("t25", "24(%rsp)"), ("c_24", "32(%rsp)"), ("t26", "40(%rsp)")], arrays=[]
	movq $0, 16(%rsp)
	movq $1, (%rsp)
	movq $2, 8(%rsp)
	# jump to block 19's label
	jmp fib_iterative_19

fib_iterative_19:
	# binary operation result for variable t25
	movq 8(%rsp), %rax
	movq 48(%rsp), %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovle %rax, %rcx
	jle skip_write_4
	movq %rax, 24(%rsp)
	skip_write_4:
	movq 24(%rsp), %rax
	test %rax, %rax
	# jump to block 21's label, for false case
	jnz fib_iterative_21
	# jump to block 20's label, for true case
	jmp fib_iterative_20

fib_iterative_21:
	movq (%rsp), %rax
	movq %rax, 40(%rsp)
	movq 40(%rsp), %rax
	addq $64, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

fib_iterative_20:
	# binary operation result for variable c_24
	movq 16(%rsp), %rax
	movq (%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 32(%rsp)
	movq (%rsp), %rax
	movq %rax, 16(%rsp)
	movq 32(%rsp), %rax
	movq %rax, (%rsp)
	# jump to block 22's label
	jmp fib_iterative_22

fib_iterative_22:
	# binary operation result for variable i_23
	movq 8(%rsp), %rax
	movq $1, %rcx
	addq %rcx, %rax
	movq %rax, 8(%rsp)
	# jump to block 19's label
	jmp fib_iterative_19

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 6 variables: [], ["res_28", "n_27", "t27", "t29", "t31"], []
	# make space on stack for 6 variables: [], ["res_28", "n_27", "t27", "t29", "t31"], []
	subq $48, %rsp
	# variable locations: args=[], locals=[("res_28", "(%rsp)"), ("n_27", "8(%rsp)"), ("t27", "16(%rsp)"), ("t29", "24(%rsp)"), ("t31", "32(%rsp)")], arrays=[]
	movq $8, 8(%rsp)
	movq $0, (%rsp)
	# variable locations: args=[], locals=[("res_28", "(%rsp)"), ("n_27", "8(%rsp)"), ("t27", "16(%rsp)"), ("t29", "24(%rsp)"), ("t31", "32(%rsp)")], arrays=[]
	movq $8, 8(%rsp)
	movq $0, (%rsp)
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 8(%rsp), %rdi
	movq 8(%rsp), %rdi
	call fib_recursive
	movq %rax, 16(%rsp)
	addq $0, %rsp
	movq 16(%rsp), %rax
	movq %rax, (%rsp)
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t28(%rip), %rdi
	movq (%rsp), %rsi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 8(%rsp), %rdi
	movq 8(%rsp), %rdi
	call fib_memoized
	movq %rax, 24(%rsp)
	addq $0, %rsp
	movq 24(%rsp), %rax
	movq %rax, (%rsp)
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t30(%rip), %rdi
	movq (%rsp), %rsi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 8(%rsp), %rdi
	movq 8(%rsp), %rdi
	call fib_iterative
	movq %rax, 32(%rsp)
	addq $0, %rsp
	movq 32(%rsp), %rax
	movq %rax, (%rsp)
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t32(%rip), %rdi
	movq (%rsp), %rsi
	movq (%rsp), %rsi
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
