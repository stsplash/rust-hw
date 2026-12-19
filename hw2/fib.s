/* Функция вычисления чисел Фибоначчи c выводом через echo $? */

.data
fmt:
	.asciz "%ld"		# формат строка для передачи в функцию scanf
n:
	.quad 0 		    # 64 битное значение переменной 

.text
.global main

main:
	pushq %rbp          # сохраняю старое значение регистра %rbp на стек
	movq %rsp, %rbp     # записываю в регистр %rbp текущее значение регистра %rsp, т.е. адрес вершины стека
	movq $fmt, %rdi		# записываю в регистр %rdi формат строку 
	movq $n, %rsi		# записываю в регистр %rsi переменную n для передачи в функцию
	movq $0, %rax		# обнуляю регистр выхода
	call scanf		    # вызываю stdin

	movq $0, %rdi		# a
	movq $1, %rsi		# b
	movq $0, %rcx		# counter
loop:
	cmpq n, %rcx		# сравниваю n с counter
	je end

	movq %rdi, %rdx     # сохраняю а в %rdx
	addq %rsi, %rdx     # прибавляю b к %rdx
	movq %rsi, %rdi     # сохраняю b в a
	movq %rdx, %rsi     # сохраняю полученную сумму в b
	addq $1, %rcx       # увеличиваю counter на 1
	jmp loop            

end:
	movq %rdi, %rax     # сохраняю результат в регистр %rax
	popq %rbp           # восстанавливаю старое значение регистра %rbp из стека
	ret