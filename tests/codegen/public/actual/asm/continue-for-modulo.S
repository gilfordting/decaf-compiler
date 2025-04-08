.data
t3:
	.string "Odd number %d: %d\n"
	.align 4
t4:
	.string "Found %d odd numbers\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# one dummy variable needed for stack alignment
	# make space on stack for 6 variables: [], ["oddCount_4", "i_3", "t0", "t1", "t2"], []
	subq $48, %rsp
	# variable locations: args=[], locals=[("oddCount_4", "(%rsp)"), ("i_3", "8(%rsp)"), ("t0", "16(%rsp)"), ("t1", "24(%rsp)"), ("t2", "32(%rsp)")], arrays=[]
	movq $0, (%rsp)
	movq $1, 8(%rsp)
	# jump to block 3's label
	jmp main_3

main_3:
	# binary operation result for variable t0
	movq 8(%rsp), %rax
	movq $10, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmovle %rax, %rcx
	movq $0, 16(%rsp)
	jle skip_write_0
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
	leaq t4(%rip), %rdi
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

main_4:
	# jump to block 7's label
	jmp main_7

main_7:
	# binary operation result for variable t2
	# 32(%rsp) <- 8(%rsp) divop $2
	movq 8(%rsp), %rax
	cqto
	movq $2, %rcx
	idivq %rcx
	movq %rdx, 32(%rsp)
	# binary operation result for variable t1
	movq 32(%rsp), %rax
	movq $0, %rcx
	cmp %rcx, %rax
	movq $1, %rax
	cmove %rax, %rcx
	movq $0, 24(%rsp)
	je skip_write_1
	movq %rax, 24(%rsp)
	skip_write_1:
	movq 24(%rsp), %rax
	test %rax, %rax
	# jump to block 9's label, for false case
	jnz main_9
	# jump to block 8's label, for true case
	jmp main_8

main_9:
	# binary operation result for variable oddCount_4
	movq (%rsp), %rax
	movq $1, %rcx
	addq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 3 function arguments in registers
	leaq t3(%rip), %rdi
	movq (%rsp), %rsi
	movq 8(%rsp), %rdx
	movq $0, %rax
	call printf
	addq $0, %rsp
	# jump to block 6's label
	jmp main_6

main_6:
	# binary operation result for variable i_3
	movq 8(%rsp), %rax
	movq $1, %rcx
	addq %rcx, %rax
	movq %rax, 8(%rsp)
	# jump to block 3's label
	jmp main_3

main_8:
	# jump to block 6's label
	jmp main_6
