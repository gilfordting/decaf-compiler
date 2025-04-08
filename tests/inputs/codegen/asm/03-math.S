.data
t0:
	.string "min int operation: result should be -2147483648, is: %d\n"
	.align 4
t2:
	.string "paren assoc: result should be 100, is: %d\n"
	.align 4
t4:
	.string "- assoc: result should be 10, is: %d\n"
	.align 4
t6:
	.string "-,+ assoc: result should be 90, is: %d\n"
	.align 4
t8:
	.string "- * assoc: result should be 80, is: %d\n"
	.align 4
t10:
	.string "result should be 46, is: %d\n"
	.align 4
t13:
	.string "*, -, uses var: result should be 11, is: %d\n"
	.align 4
t16:
	.string "*,- assoc: result should be 2, is: %d\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# make space on stack for 10 variables: [], ["i1_3", "t1", "t3", "t5", "t7", "t9", "t11", "t12", "t14", "t15"], []
	subq $80, %rsp
	# variable locations: args=[], locals=[("i1_3", "(%rsp)"), ("t1", "8(%rsp)"), ("t3", "16(%rsp)"), ("t5", "24(%rsp)"), ("t7", "32(%rsp)"), ("t9", "40(%rsp)"), ("t11", "48(%rsp)"), ("t12", "56(%rsp)"), ("t14", "64(%rsp)"), ("t15", "72(%rsp)")], arrays=[]
	# binary operation result for variable i1_3
	movq $-2147483647, %rax
	movq $1, %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t0(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t1
	movq $100, %rax
	movq $50, %rcx
	subq %rcx, %rax
	movq %rax, 8(%rsp)
	# binary operation result for variable i1_3
	movq 8(%rsp), %rax
	movq $2, %rcx
	imulq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t2(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t3
	movq $50, %rax
	movq $40, %rcx
	addq %rcx, %rax
	movq %rax, 16(%rsp)
	# binary operation result for variable i1_3
	movq $100, %rax
	movq 16(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t4(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t5
	movq $50, %rax
	movq $40, %rcx
	subq %rcx, %rax
	movq %rax, 24(%rsp)
	# binary operation result for variable i1_3
	movq $100, %rax
	movq 24(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t6(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t7
	movq $5, %rax
	movq $4, %rcx
	imulq %rcx, %rax
	movq %rax, 32(%rsp)
	# binary operation result for variable i1_3
	movq $100, %rax
	movq 32(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t8(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t9
	movq $10, %rax
	movq $5, %rcx
	imulq %rcx, %rax
	movq %rax, 40(%rsp)
	# binary operation result for variable i1_3
	movq 40(%rsp), %rax
	movq $4, %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t10(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	movq $3, (%rsp)
	# binary operation result for variable t11
	movq (%rsp), %rax
	movq (%rsp), %rcx
	imulq %rcx, %rax
	movq %rax, 48(%rsp)
	# binary operation result for variable t12
	movq $0, %rax
	movq $2, %rcx
	subq %rcx, %rax
	movq %rax, 56(%rsp)
	# binary operation result for variable i1_3
	movq 48(%rsp), %rax
	movq 56(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t13(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# binary operation result for variable t14
	movq $3, %rax
	movq $4, %rcx
	imulq %rcx, %rax
	movq %rax, 64(%rsp)
	# binary operation result for variable t15
	movq $2, %rax
	movq $5, %rcx
	imulq %rcx, %rax
	movq %rax, 72(%rsp)
	# binary operation result for variable i1_3
	movq 64(%rsp), %rax
	movq 72(%rsp), %rcx
	subq %rcx, %rax
	movq %rax, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t16(%rip), %rdi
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
