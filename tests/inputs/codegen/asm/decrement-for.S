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
	# Allocating dummy variable because pre call ritual changes stack
	# one dummy variable needed for stack alignment
	# make space on stack for 8 variables: [], ["i_3", "sum_4", "t0", "t4", "t8", "j_5", "t9"], []
	subq $64, %rsp
	# variable locations: args=[], locals=[("i_3", "(%rsp)"), ("sum_4", "8(%rsp)"), ("t0", "16(%rsp)"), ("t4", "24(%rsp)"), ("t8", "32(%rsp)"), ("j_5", "40(%rsp)"), ("t9", "48(%rsp)")], arrays=[]
	movq $0, 8(%rsp)
	movq $10, (%rsp)
	# jump to block 3's label
	jmp main_3

main_3:
	# binary operation result for variable t0
	movq (%rsp), %rax
	movq $0, %rcx
	test %rax, %rcx
	cmovg $1, 16(%rsp)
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
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t3(%rip), %rdi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	movq $20, 16(%rsp)
	# jump to block 7's label
	jmp main_7

main_7:
	# binary operation result for variable t4
	movq 16(%rsp), %rax
	movq $0, %rcx
	test %rax, %rcx
	cmovg $1, 40(%rsp)
	movq 40(%rsp), %rax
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
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t7(%rip), %rdi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	movq $3, 32(%rsp)
	# jump to block 11's label
	jmp main_11

main_11:
	# binary operation result for variable t8
	movq 32(%rsp), %rax
	movq $0, %rcx
	test %rax, %rcx
	cmovg $1, 64(%rsp)
	movq 64(%rsp), %rax
	test %rax, %rax
	# jump to block 13's label, for false case
	jnz main_13
	# jump to block 12's label, for true case
	jmp main_12

main_13:
	addq $24, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1

main_12:
	movq 32(%rsp), %rax
	movq %rax, 72(%rsp)
	# jump to block 15's label
	jmp main_15

main_15:
	# binary operation result for variable t9
	movq 72(%rsp), %rax
	movq $0, %rcx
	test %rax, %rcx
	cmovg $1, 80(%rsp)
	movq 80(%rsp), %rax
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
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# jump to block 14's label
	jmp main_14

main_14:
	# binary operation result for variable i_3
	movq 40(%rsp), %rax
	movq %rax, 40(%rsp)
	subq $1, 40(%rsp)
	# jump to block 11's label
	jmp main_11

main_16:
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t10(%rip), %rdi
	movq 32(%rsp), %rsi
	movq 72(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# jump to block 18's label
	jmp main_18

main_18:
	# binary operation result for variable j_5
	movq 80(%rsp), %rax
	movq %rax, 80(%rsp)
	subq $1, 80(%rsp)
	# jump to block 15's label
	jmp main_15

main_8:
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t5(%rip), %rdi
	movq 16(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# jump to block 10's label
	jmp main_10

main_10:
	# binary operation result for variable i_3
	movq 24(%rsp), %rax
	movq %rax, 24(%rsp)
	subq $2, 24(%rsp)
	# jump to block 7's label
	jmp main_7

main_4:
	# binary operation result for variable sum_4
	movq 8(%rsp), %rax
	movq %rax, 8(%rsp)
	addq (%rsp), 8(%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t1(%rip), %rdi
	movq (%rsp), %rsi
	movq 8(%rsp), %rdx
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# jump to block 6's label
	jmp main_6

main_6:
	# binary operation result for variable i_3
	movq 8(%rsp), %rax
	movq %rax, 8(%rsp)
	subq $1, 8(%rsp)
	# jump to block 3's label
	jmp main_3
