	.file	"rtest"
	.text
	.globl	main
	.p2align	2
	.type	main,@function
main:
	.cfi_startproc
	stp	x30, x19, [sp, #-16]!
	.cfi_def_cfa_offset 16
	.cfi_offset w19, -8
	.cfi_offset w30, -16
	mov	w0, #65
	bl	_put_char
	mov	w0, #10
	bl	_put_char
	mov	w0, #42
	mov	w1, wzr
	bl	_put_i8
	mov	w0, #32
	bl	_put_char
	mov	w0, #42
	mov	w1, #1
	bl	_put_i8
	mov	w0, #32
	bl	_put_char
	mov	w0, #42
	mov	w1, #2
	bl	_put_i8
	mov	w0, #32
	bl	_put_char
	mov	w0, #42
	mov	w1, #3
	bl	_put_i8
	mov	w0, #10
	bl	_put_char
	mov	w0, #1024
	mov	w1, wzr
	bl	_put_i16
	mov	w0, #32
	bl	_put_char
	mov	w0, #1024
	mov	w1, #1
	bl	_put_i16
	mov	w0, #32
	bl	_put_char
	mov	w0, #1024
	mov	w1, #2
	bl	_put_i16
	mov	w0, #32
	bl	_put_char
	mov	w0, #1024
	mov	w1, #3
	bl	_put_i16
	mov	w0, #10
	bl	_put_char
	mov	w0, #7616
	mov	w1, #1
	movk	w0, #65534, lsl #16
	bl	_put_i32
	mov	w0, #32
	bl	_put_char
	mov	w0, #255
	mov	w1, #3
	bl	_put_i32
	mov	w0, #10
	bl	_put_char
	mov	x19, #5866
	mov	w1, #1
	movk	x19, #19632, lsl #16
	movk	x19, #2, lsl #32
	mov	x0, x19
	bl	_put_i64
	mov	w0, #32
	bl	_put_char
	mov	x0, x19
	mov	w1, #3
	bl	_put_i64
	mov	w0, #10
	ldp	x30, x19, [sp], #16
	b	_put_char
.Lfunc_end0:
	.size	main, .Lfunc_end0-main
	.cfi_endproc

	.section	".note.GNU-stack","",@progbits
