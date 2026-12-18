
defmodule Advent do
  def read_lines(filename) do
    filename
    |> File.read!()
    |> String.split()
    |> Enum.map(&String.to_integer/1)
  end

  def get_element_counts(lines) do
    lines
    |> Enum.frequencies()
    |> Map.to_list()
    |> Enum.sort_by(fn {_id, count} -> count end, :desc)
    |> Enum.take(3)
  end

  def get_top_product(sorted_counts) do
    Enum.reduce(sorted_counts, 1, fn {id, _count}, acc ->
      acc * id
    end)
  end

  def main do
    "input.txt"
    |> read_lines()
    |> get_element_counts()
    |> get_top_product()
    |> IO.puts()
  end
end

Advent.main()
