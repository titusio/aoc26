Console.WriteLine("Hello, World!");

string content = File.ReadAllText("test.txt");

var instructions = "[9][*9][bksp]";
instructions = instructions.Replace("][", "] [");

var ins = instructions.Split(" ");


for (int i = 1; i <= 3; i++)
{
    for (int j = 0; j < i; j++)
    {
    }
}

string ApplyInstruction(string instruction, string d)
{
    instruction = instruction.Trim('[', ']');

    if (instruction.Contains("oct"))
    {
        int number = int.Parse(d);
        d = Convert.ToString(number, 8);
    }
    else if (instruction.Contains("bksp"))
    {
        d = d.Remove(d.Length - 1, 1);
    }
    else if (instruction.Contains("->"))
    {
        string[] parts = instruction.Split();
        d = d.Replace(parts[0], parts[1]);
    }
    else if (instruction.Contains("*"))
    {
        int number = int.Parse(d);
        int mult = int.Parse(instruction.Replace("*", ""));
        d = (number * mult).ToString();
    }
    else if (instruction.Contains("/"))
    {
        int number = int.Parse(d);
        int div = int.Parse(instruction.Replace("/", ""));
        d = (number / div).ToString();
    }
    else
    {
        if (d == "0")
        {
            d = instruction;
        }
        else
        {
            d += instruction;
        }
    }

    return d;
}