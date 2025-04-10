.data
t1:
	.string "2 + 3 * 4 = %d (should be 14)\n"
	.align 4
t3:
	.string "10 - 6 / 2 = %d (should be 7)\n"
	.align 4
t5:
	.string "8 - 4 - 2 = %d (should be 2)\n"
	.align 4
t7:
	.string "(2 + 3) * 4 = %d (should be 20)\n"
	.align 4
t10:
	.string "true && false || true is true (correct)\n"
	.align 4
t11:
	.string "true && false || true is false (wrong)\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 8 variables: [], ["b_4", "result_3", "t0", "t2", "t4", "t6", "t8", "t9"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("b_4", "(%rsp)"), ("result_3", "8(%rsp)"), ("t0", "16(%rsp)"), ("t2", "24(%rsp)"), ("t4", "32(%rsp)"), ("t6", "40(%rsp)"), ("t8", "48(%rsp)"), ("t9", "56(%rsp)")], arrays=[]
	# binary operation result for variable t0
	movq $3, %rax
	movq $4, %rcx
	imulq %rcx, %rax
	movq %rax, 16(%rsp)
	# binary operation result for variable result_3
	movq $2, %rax
	movq 16(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t1(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t2
	# 24(%rsp) <- $6 divop $2
	movq $6, %rax
	cqto
	movq $2, %rcx
	idivq %rcx
	movq %rax, 24(%rsp)
	# binary operation result for variable result_3
	movq $10, %rax
	movq 24(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t3(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t4
	movq $8, %rax
	movq $4, %rcx
	subq %rcx, %rax
	movq %rax, 32(%rsp)
	# binary operation result for variable result_3
	movq 32(%rsp), %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t5(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t6
	movq $2, %rax
	movq $3, %rcx
	addq %rcx, %rax
	movq %rax, 40(%rsp)
	# binary operation result for variable result_3
	movq 40(%rsp), %rax
	movq $4, %rcx
	imulq %rcx, %rax
	movq %rax, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t7(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t8
	movq $1, %rax
	movq $0, %rcx
	andq %rcx, %rax
	test %rax, %rax
	movq $0, %rax
	cmove %rax, %rcx
	movq $0, 48(%rsp)
	jne skip_write_8
	movq %rax, 48(%rsp)
	skip_write_8:
	movq $1, %rax
	cmovne %rax, %rcx
	movq $0, 48(%rsp)
	je skip_write_9
	movq %rax, 48(%rsp)
	skip_write_9:
	# binary operation result for variable b_4
	movq 48(%rsp), %rax
	movq $1, %rcx
	orq %rcx, %rax
	test %rax, %rax
	movq $0, %rax
	cmove %rax, %rcx
	movq $0, (%rsp)
	jne skip_write_10
	movq %rax, (%rsp)
	skip_write_10:
	movq $1, %rax
	cmovne %rax, %rcx
	movq $0, (%rsp)
	je skip_write_11
	movq %rax, (%rsp)
	skip_write_11:
	# jump to block 3's label
	jmp main_3

main_3:
	movq (%rsp), %rax
	movq %rax, 56(%rsp)
	movq 56(%rsp), %rax
	test %rax, %rax
	# jump to block 5's label, for false case
	jnz main_5
	# jump to block 4's label, for true case
	jmp main_4

main_5:
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t11(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 6's label
	jmp main_6

main_6:
	addq $64, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

main_4:
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t10(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 6's label
	jmp main_6