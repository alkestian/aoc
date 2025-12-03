package utils

import (
	"bufio"
	"fmt"
	"os"
)

func InputReader() ([]string, error) {
	file, err := os.Open("./input.txt")
	if err != nil {
		return nil, fmt.Errorf("error opening input file: %w", err)
	}

	scanner := bufio.NewScanner(file)
	var lines []string
	for scanner.Scan() {
		lines = append(lines, scanner.Text())
	}

	err = file.Close()
	if err != nil {
		return nil, fmt.Errorf("error closing input file: %w", err)
	}
	return lines, nil
}
