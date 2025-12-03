package day1

import (
	"github.com/Alkestian/AdventOfCode/utils"
	"strconv"
)

func main() {
	input, err := utils.InputReader()
	if err != nil {
		panic(err)
	}

}

func part1(input []string) ([]string, error) {
	var password []string
	var dial []int
	for i := range 99 {
		dial = append(dial, i)
	}
	currentPos := 50

	for _, instruction := range input {
		turn, err := strconv.Atoi(instruction[1:])
		if err != nil {
			return nil, err
		}
		if currentPos-turn < 0 {

		} else if currentPos+turn > 99 {

		}

		password = append(password, strconv.Itoa(dial[turn]))

	}

	return password, nil
}
