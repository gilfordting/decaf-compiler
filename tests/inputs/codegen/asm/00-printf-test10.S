.data
t10:
	.string "Hello Decaf\n"
	.align 4

.text
.globl main

do_print:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# one dummy variable needed for stack alignment
	# make space on stack for 16 variables: [], ["t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9"], [("a_3", 5)]
	subq $128, %rsp
	# variable locations: args=[], locals=[("t0", "40(%rsp)"), ("t1", "48(%rsp)"), ("t2", "56(%rsp)"), ("t3", "64(%rsp)"), ("t4", "72(%rsp)"), ("t5", "80(%rsp)"), ("t6", "88(%rsp)"), ("t7", "96(%rsp)"), ("t8", "104(%rsp)"), ("t9", "112(%rsp)")], arrays=[("a_3", "(%rsp)")]
	movq $1, 40(%rsp)
	movq $0, 48(%rsp)
	movq 48(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 40(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $2, 56(%rsp)
	movq $1, 64(%rsp)
	movq 64(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 56(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $3, 72(%rsp)
	movq $2, 80(%rsp)
	movq 80(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 72(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $4, 88(%rsp)
	movq $3, 96(%rsp)
	movq 96(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 88(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $5, 104(%rsp)
	movq $4, 112(%rsp)
	movq 112(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 104(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t10(%rip), %rdi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $128, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
	# Deallocating another dummy variable because of what `call` did to stack
	# Deallocating another variable group of size 1

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# save caller-saved registers
	call do_print
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 1
