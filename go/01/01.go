package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type Entry struct {
	ID    int
	Count int
}

func readLines(filename string) []string {
	data, err := os.ReadFile(filename)
	if err != nil {
		panic(err)
	}

	return strings.Split(strings.TrimSpace(string(data)), "\n")
}

func getElementCounts(lines []string) []Entry {
	counts := make(map[int]int)

	for _, line := range lines {
		id, err := strconv.Atoi(line)
		if err != nil {
			panic(err)
		}

		counts[id]++
	}

	entries := make([]Entry, 0, len(counts))

	for id, count := range counts {
		entries = append(entries, Entry{
			ID:    id,
			Count: count,
		})
	}

	sort.Slice(entries, func(i, j int) bool {
		return entries[i].Count > entries[j].Count
	})

	if len(entries) > 3 {
		entries = entries[:3]
	}

	return entries
}

func getTopProduct(entries []Entry) int {
	product := 1

	for _, entry := range entries {
		product *= entry.ID
	}

	return product
}

func main() {
	lines := readLines("input2.txt")
	counts := getElementCounts(lines)

	fmt.Println(getTopProduct(counts))
}
