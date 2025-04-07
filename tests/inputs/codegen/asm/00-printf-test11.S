.data
t12:
	.string "Hello Decaf\n"
	.align 4

.text
.globl main

do_print:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# Allocating dummy variable because pre call ritual changes stack
	# make space on stack for 18 variables: [], ["t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8", "t9", "t10", "t11"], [("a_3", 6)]
	subq $144, %rsp
	# variable locations: args=[], locals=[("t0", "48(%rsp)"), ("t1", "56(%rsp)"), ("t2", "64(%rsp)"), ("t3", "72(%rsp)"), ("t4", "80(%rsp)"), ("t5", "88(%rsp)"), ("t6", "96(%rsp)"), ("t7", "104(%rsp)"), ("t8", "112(%rsp)"), ("t9", "120(%rsp)"), ("t10", "128(%rsp)"), ("t11", "136(%rsp)")], arrays=[("a_3", "(%rsp)")]
	movq $1, 48(%rsp)
	movq $0, 56(%rsp)
	movq 56(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 48(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $2, 64(%rsp)
	movq $1, 72(%rsp)
	movq 72(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 64(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $3, 80(%rsp)
	movq $2, 88(%rsp)
	movq 88(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 80(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $4, 96(%rsp)
	movq $3, 104(%rsp)
	movq 104(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 96(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $5, 112(%rsp)
	movq $4, 120(%rsp)
	movq 120(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 112(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	movq $6, 128(%rsp)
	movq $5, 136(%rsp)
	movq 136(%rsp), %rdi
	# moving base stack location of a_3 into %rbx, for array write
	movq %rsp, %rbx
	movq 128(%rsp), %rax
	movq %rax, (%rbx,%rdi,8)
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t12(%rip), %rdi
	movq $0, %rax
	call printf
	# Allocating dummy variable because `call` changes stack
	addq $0, %rsp
	addq $152, %rsp
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
	# Deallocating one dummy variables because post call ritual changes stack
	# Deallocating one variable groups of size 0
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
