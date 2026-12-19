defmodule Advent do
   
    def read_sequence(filename) do
        filename
        |> File.read!()
        |> String.trim()
        |> String.graphemes()
    end

    def next_in_queue(queue) do
        case :queue.out(queue) do
            {{:value, item}, rest} ->
            {:queue.in(item, rest), item}

            {:empty, queue} ->
            {queue, nil}
        end
    end


    def advance_robot_to(queue, destination) do
        advance_robot_to(queue, destination, 0)
    end

    defp advance_robot_to(queue, destination, count) do
        {queue, _current} = next_in_queue(queue)
        count = count + 1

        case :queue.peek(queue) do
            {:value, ^destination} ->
                {queue, count}

            _ ->
                advance_robot_to(queue, destination, count)
        end
    end


    def process_instructions(sequence) do
        robo_queue = :queue.from_list(["r", "o", "y", "g", "b", "v"])

        {_final_queue, total_moves} =
        Enum.reduce(sequence, {robo_queue, 0}, fn instruction, {queue, total} ->
            {updated_queue, moves} = advance_robot_to(queue, instruction)
            {updated_queue, total + moves}
        end)

        total_moves
    end

    def main do
        "input.txt"
        |> read_sequence()
        |> process_instructions()
    end
end

Advent.main() |> IO.inspect()