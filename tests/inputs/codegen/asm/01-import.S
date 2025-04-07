.data
t0:
	.string "Hello, World.\n"
	.align 4

.text
.globl main

main:
	# pre-call ritual
	pushq %rbp
	movq %rsp, %rbp
	# save caller-saved registers
	# storing 1 function arguments in registers
	leaq t0(%rip), %rdi
	movq $0, %rax
	call printf
	addq $0, %rsp
	# C convention: main must return 0
	movq $0, %rax
	# post-call ritual
	movq %rbp, %rsp
	popq %rbp
	ret
