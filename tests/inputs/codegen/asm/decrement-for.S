.data
t1:
	.string "Current i: %d, Sum: %d\n"
	.align 4
t2:
	.string "Final sum of numbers from 10 to 1: %d\n"
	.align 4
t3:
	.string "\nCounting down by 2:\n"
	.align 4
t5:
	.string "%d "
	.align 4
t6:
	.string "\n"
	.align 4
t7:
	.string "\nNested loops with decrement:\n"
	.align 4
t10:
	.string "(%d,%d) "
	.align 4
t11:
	.string "\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 8 variables: [], ["sum_4", "i_3", "t0", "t4", "t8", "j_5", "t9"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("sum_4", "(%rsp)"), ("i_3", "8(%rsp)"), ("t0", "16(%rsp)"), ("t4", "24(%rsp)"), ("t8", "32(%rsp)"), ("j_5", "40(%rsp)"), ("t9", "48(%rsp)")], arrays=[]
	movq $0, (%rsp)
	movq $10, 8(%rsp)
	# jump to block 3's label
	jmp main_3

main_3:
	# binary operation result for variable t0
	movq 8(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovg %rax, %rcx
	movq $0, 16(%rsp)
	jg skip_write_0
	movq %rax, 16(%rsp)
	skip_write_0:
	movq 16(%rsp), %rax
	test %rax, %rax
	# jump to block 5's label, for false case
	jnz main_5
	# jump to block 4's label, for true case
	jmp main_4

main_5:
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t2(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t3(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	movq $20, 8(%rsp)
	# jump to block 7's label
	jmp main_7

main_7:
	# binary operation result for variable t4
	movq 8(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovg %rax, %rcx
	movq $0, 24(%rsp)
	jg skip_write_1
	movq %rax, 24(%rsp)
	skip_write_1:
	movq 24(%rsp), %rax
	test %rax, %rax
	# jump to block 9's label, for false case
	jnz main_9
	# jump to block 8's label, for true case
	jmp main_8

main_9:
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t6(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t7(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	movq $3, 8(%rsp)
	# jump to block 11's label
	jmp main_11

main_11:
	# binary operation result for variable t8
	movq 8(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovg %rax, %rcx
	movq $0, 32(%rsp)
	jg skip_write_2
	movq %rax, 32(%rsp)
	skip_write_2:
	movq 32(%rsp), %rax
	test %rax, %rax
	# jump to block 13's label, for false case
	jnz main_13
	# jump to block 12's label, for true case
	jmp main_12

main_13:
	addq $64, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret

main_12:
	movq 8(%rsp), %rax
	movq %rax, 40(%rsp)
	# jump to block 15's label
	jmp main_15

main_15:
	# binary operation result for variable t9
	movq 40(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovg %rax, %rcx
	movq $0, 48(%rsp)
	jg skip_write_3
	movq %rax, 48(%rsp)
	skip_write_3:
	movq 48(%rsp), %rax
	test %rax, %rax
	# jump to block 17's label, for false case
	jnz main_17
	# jump to block 16's label, for true case
	jmp main_16

main_17:
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t11(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 14's label
	jmp main_14

main_14:
	# binary operation result for variable i_3
	movq 8(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# jump to block 11's label
	jmp main_11

main_16:
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t10(%rip), %rdi
	movq 8(%rsp), %rsi
	movq 40(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 18's label
	jmp main_18

main_18:
	# binary operation result for variable j_5
	movq 40(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 40(%rsp)
	# jump to block 15's label
	jmp main_15

main_8:
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t5(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 10's label
	jmp main_10

main_10:
	# binary operation result for variable i_3
	movq 8(%rsp), %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# jump to block 7's label
	jmp main_7

main_4:
	# binary operation result for variable sum_4
	movq (%rsp), %rax
	movq 8(%rsp), %rcx
	addq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq 8(%rsp), %rsi
	movq (%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 6's label
	jmp main_6

main_6:
	# binary operation result for variable i_3
	movq 8(%rsp), %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# jump to block 3's label
	jmp main_3
