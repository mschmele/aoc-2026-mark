package main

import (
	"fmt"
	"os"
	"strings"
)

func readSequence(filename string) string {
	data, err := os.ReadFile(filename)
	if err != nil {
		panic(err)
	}

	return strings.TrimSpace(string(data))
}

func advanceRobotTo(
	sequence []rune,
	position *int,
	destination rune,
) int {
	count := 0

	for {
		*position = (*position + 1) % len(sequence)
		count++

		if sequence[*position] == destination {
			return count
		}
	}
}

func processInstructions(instructions string) int {
	sequence := []rune{'r', 'o', 'y', 'g', 'b', 'v'}

	position := 0
	totalMoves := 0

	for _, instruction := range instructions {
		moves := advanceRobotTo(
			sequence,
			&position,
			instruction,
		)

		totalMoves += moves
	}

	return totalMoves
}

func main() {
	instructions := readSequence("input.txt")
	result := processInstructions(instructions)

	fmt.Println(result)
}
