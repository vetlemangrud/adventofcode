package day01

import "core:fmt"
import "core:os"
import "core:slice"
import "core:strconv"
import "core:strings"

str_to_int :: proc(input: string) -> int {
	v, ok := strconv.parse_int(input, 10)
	if !ok {panic("Failed reading strin")}
	return v
}

part1 :: proc(input: string) {
	input, err := strings.split_lines(input)
	if err != nil {
		fmt.printfln("Failed splitting lines")
		return
	}
	nums, err2 := slice.mapper(input[:len(input) - 1], str_to_int)
	if err != nil {return}
	for i: int = 0; i < len(nums) - 2; i += 1 {
		for j: int = i + 1; j < len(nums) - 1; j += 1 {
			if nums[i] + nums[j] == 2020 {
				fmt.println("i", nums[i], "j", nums[j], nums[i] * nums[j])
			}
		}
	}
}
part2 :: proc(input: string) {
	input, err := strings.split_lines(input)
	if err != nil {
		fmt.printfln("Failed splitting lines")
		return
	}
	nums, err2 := slice.mapper(input[:len(input) - 1], str_to_int)
	if err != nil {return}
	for i: int = 0; i < len(nums) - 2; i += 1 {
		for j: int = i + 1; j < len(nums) - 1; j += 1 {
			for k: int = j + 1; k < len(nums); k += 1 {
				if nums[i] + nums[j] + nums[k] == 2020 {
					fmt.println("i", nums[i], "j", nums[j], "k", nums[k], nums[i] * nums[j] * nums[k])
				}
			}
		}
	}
}


main :: proc() {
	input, err := os.read_entire_file("input", context.allocator)
	if err != nil {return}
	defer delete(input, context.allocator)
	it := string(input)
	part1(it)
	part2(it)
}
