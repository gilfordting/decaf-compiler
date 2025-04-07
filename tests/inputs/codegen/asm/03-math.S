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
	# Allocating dummy variable because pre call ritual changes stack
	# make space on stack for 10 variables: [], ["i1_3", "t1", "t3", "t5", "t7", "t9", "t11", "t12", "t14", "t15"], []
	subq $80, %rsp
	# variable locations: args=[], locals=[("i1_3", "(%rsp)"), ("t1", "8(%rsp)"), ("t3", "16(%rsp)"), ("t5", "24(%rsp)"), ("t7", "32(%rsp)"), ("t9", "40(%rsp)"), ("t11", "48(%rsp)"), ("t12", "56(%rsp)"), ("t14", "64(%rsp)"), ("t15", "72(%rsp)")], arrays=[]
	# binary operation result for variable i1_3
	movq $-2147483647, (%rsp)
	subq $1, (%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t0(%rip), %rdi
	movq (%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t1
	movq $100, 16(%rsp)
	subq $50, 16(%rsp)
	# binary operation result for variable i1_3
	movq 16(%rsp), %rax
	movq %rax, 8(%rsp)
	imulq $2, 8(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t2(%rip), %rdi
	movq 8(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t3
	movq $50, 32(%rsp)
	subq $40, 32(%rsp)
	# binary operation result for variable i1_3
	movq $100, 16(%rsp)
	subq 32(%rsp), 16(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t4(%rip), %rdi
	movq 16(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t5
	movq $50, 48(%rsp)
	addq $40, 48(%rsp)
	# binary operation result for variable i1_3
	movq $100, 24(%rsp)
	subq 48(%rsp), 24(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t6(%rip), %rdi
	movq 24(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t7
	movq $5, 64(%rsp)
	imulq $4, 64(%rsp)
	# binary operation result for variable i1_3
	movq $100, 32(%rsp)
	subq 64(%rsp), 32(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t8(%rip), %rdi
	movq 32(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t9
	movq $10, 80(%rsp)
	imulq $5, 80(%rsp)
	# binary operation result for variable i1_3
	movq 80(%rsp), %rax
	movq %rax, 40(%rsp)
	subq $4, 40(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t10(%rip), %rdi
	movq 40(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	movq $3, 48(%rsp)
	# binary operation result for variable t11
	movq 48(%rsp), %rax
	movq %rax, 96(%rsp)
	imulq 48(%rsp), 96(%rsp)
	# binary operation result for variable t12
	movq $0, 104(%rsp)
	subq $2, 104(%rsp)
	# binary operation result for variable i1_3
	movq 96(%rsp), %rax
	movq %rax, 48(%rsp)
	subq 104(%rsp), 48(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t13(%rip), %rdi
	movq 48(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# binary operation result for variable t14
	movq $3, 120(%rsp)
	imulq $4, 120(%rsp)
	# binary operation result for variable t15
	movq $2, 128(%rsp)
	imulq $5, 128(%rsp)
	# binary operation result for variable i1_3
	movq 120(%rsp), %rax
	movq %rax, 56(%rsp)
	subq 128(%rsp), 56(%rsp)
	# save caller-saved registers
	# storing 2 function arguments in registers
	leaq t16(%rip), %rdi
	movq 56(%rsp), %rsi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $16, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating two dummy variables because post call ritual changes stack
	# Deallocating two variable groups of size 1 and 1
