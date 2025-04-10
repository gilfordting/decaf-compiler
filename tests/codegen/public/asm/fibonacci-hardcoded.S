.data
base_cases_5:
	.zero 16
	.align 4
memoization_6:
	.zero 800
	.align 4
is_memoized_7:
	.zero 800
	.align 4
t33:
	.string "recursive: %d\n"
	.align 4
t35:
	.string "memoized: %d\n"
	.align 4
t37:
	.string "iterative: %d\n"
	.align 4

.text
.globl main

fib_recursive:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 12 variables: ["n_10"], ["t1", "t3", "t4", "l_11", "r_12", "t6", "t5", "t8", "t7", "t9", "t2"], []
	subq $96, %rsp
	movq %rdi, 88(%rsp)
	# variable locations: args=[("n_10", "88(%rsp)")], locals=[("t1", "(%rsp)"), ("t3", "8(%rsp)"), ("t4", "16(%rsp)"), ("l_11", "24(%rsp)"), ("r_12", "32(%rsp)"), ("t6", "40(%rsp)"), ("t5", "48(%rsp)"), ("t8", "56(%rsp)"), ("t7", "64(%rsp)"), ("t9", "72(%rsp)"), ("t2", "80(%rsp)")], arrays=[]
	# jump to block 3's label
	jmp fib_recursive_3

fib_recursive_3:
	# binary operation result for variable t1
	movq 88(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, (%rsp)
	je skip_write_12
	movq %rax, (%rsp)
	skip_write_12:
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
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, 80(%rsp)
	je skip_write_13
	movq %rax, 80(%rsp)
	skip_write_13:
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

fib_memoized:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 20 variables: ["n_15"], ["t10", "t11", "t12", "t13", "res_16", "t15", "r_18", "l_17", "t18", "t17", "t20", "t19", "t21", "t22", "t23", "t24", "t25", "t16"], []
	subq $160, %rsp
	movq %rdi, 144(%rsp)
	# variable locations: args=[("n_15", "144(%rsp)")], locals=[("t10", "(%rsp)"), ("t11", "8(%rsp)"), ("t12", "16(%rsp)"), ("t13", "24(%rsp)"), ("res_16", "32(%rsp)"), ("t15", "40(%rsp)"), ("r_18", "48(%rsp)"), ("l_17", "56(%rsp)"), ("t18", "64(%rsp)"), ("t17", "72(%rsp)"), ("t20", "80(%rsp)"), ("t19", "88(%rsp)"), ("t21", "96(%rsp)"), ("t22", "104(%rsp)"), ("t23", "112(%rsp)"), ("t24", "120(%rsp)"), ("t25", "128(%rsp)"), ("t16", "136(%rsp)")], arrays=[]
	# jump to block 9's label
	jmp fib_memoized_9

fib_memoized_9:
	movq 144(%rsp), %rdi
	movq is_memoized_7(,%rdi,8), %rax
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
	# binary operation result for variable t15
	movq 144(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, 40(%rsp)
	je skip_write_14
	movq %rax, 40(%rsp)
	skip_write_14:
	movq 40(%rsp), %rax
	test %rax, %rax
	# jump to block 17's label, for false case
	jnz fib_memoized_17
	# jump to block 14's label, for true case
	jmp fib_memoized_14

fib_memoized_17:
	# binary operation result for variable t16
	movq 144(%rsp), %rax
	movq $1, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, 136(%rsp)
	je skip_write_15
	movq %rax, 136(%rsp)
	skip_write_15:
	movq 136(%rsp), %rax
	test %rax, %rax
	# jump to block 15's label, for false case
	jnz fib_memoized_15
	# jump to block 14's label, for true case
	jmp fib_memoized_14

fib_memoized_15:
	# binary operation result for variable t18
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
	movq %rax, 56(%rsp)
	# binary operation result for variable t20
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
	movq %rax, 48(%rsp)
	# binary operation result for variable res_16
	movq 56(%rsp), %rax
	movq 48(%rsp), %rcx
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
	movq %rax, memoization_6(,%rdi,8)
	movq $1, 112(%rsp)
	movq 144(%rsp), %rax
	movq %rax, 120(%rsp)
	movq 120(%rsp), %rdi
	movq 112(%rsp), %rax
	movq %rax, is_memoized_7(,%rdi,8)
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
	movq memoization_6(,%rdi,8), %rax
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
	# make space on stack for 8 variables: ["n_21"], ["b_23", "i_24", "a_22", "t26", "c_25", "t27"], []
	subq $64, %rsp
	movq %rdi, 48(%rsp)
	# variable locations: args=[("n_21", "48(%rsp)")], locals=[("b_23", "(%rsp)"), ("i_24", "8(%rsp)"), ("a_22", "16(%rsp)"), ("t26", "24(%rsp)"), ("c_25", "32(%rsp)"), ("t27", "40(%rsp)")], arrays=[]
	movq $0, 16(%rsp)
	movq $1, (%rsp)
	movq $2, 8(%rsp)
	# jump to block 19's label
	jmp fib_iterative_19

fib_iterative_19:
	# binary operation result for variable t26
	movq 8(%rsp), %rax
	movq 48(%rsp), %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovle %rax, %rcx
	movq $0, 24(%rsp)
	jle skip_write_16
	movq %rax, 24(%rsp)
	skip_write_16:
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
	# binary operation result for variable c_25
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
	# binary operation result for variable i_24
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
	# make space on stack for 10 variables: [], ["res_29", "n_28", "t28", "t29", "t30", "t31", "t32", "t34", "t36"], []
	subq $80, %rsp
	# variable locations: args=[], locals=[("res_29", "(%rsp)"), ("n_28", "8(%rsp)"), ("t28", "16(%rsp)"), ("t29", "24(%rsp)"), ("t30", "32(%rsp)"), ("t31", "40(%rsp)"), ("t32", "48(%rsp)"), ("t34", "56(%rsp)"), ("t36", "64(%rsp)")], arrays=[]
	movq $8, 8(%rsp)
	movq $0, (%rsp)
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
	movq 8(%rsp), %rdi
	call fib_recursive
	movq %rax, 48(%rsp)
	addq $0, %rsp
	movq 48(%rsp), %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t33(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 8(%rsp), %rdi
	call fib_memoized
	movq %rax, 56(%rsp)
	addq $0, %rsp
	movq 56(%rsp), %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t35(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	movq 8(%rsp), %rdi
	call fib_iterative
	movq %rax, 64(%rsp)
	addq $0, %rsp
	movq 64(%rsp), %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t37(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	addq $80, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret