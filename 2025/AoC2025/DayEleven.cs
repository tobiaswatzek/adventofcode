using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.IO;
using System.Linq;
using System.Threading.Tasks;

namespace AoC2025;

public class DayEleven
{
    public static async Task Run()
    {
        var devicesAndOutputs = await File.ReadLinesAsync("./inputs/11.txt")
            .ToDictionaryAsync(l => l[..3], l => l[5..].Split(' ').ToHashSet()
            );


        //  SolvePartOne(devicesAndOutputs);
        SolvePartTwo(devicesAndOutputs);
    }


    private static int FindPathsToOut(string current,
        Dictionary<string, HashSet<string>> devicesAndOutputs)
    {
        if (current == "out")
        {
            return 1;
        }

        var sum = 0;
        foreach (var nextDevice in devicesAndOutputs[current])
        {
            sum += FindPathsToOut(nextDevice, devicesAndOutputs);
        }

        return sum;
    }


    private static void SolvePartOne(
        Dictionary<string, HashSet<string>> devicesAndOutputs)
    {
        var pathsToOut = FindPathsToOut("you", devicesAndOutputs);

        Console.WriteLine($"Part One: {pathsToOut}");
    }


    private static int FindPathsToOutThatVisited(string current,
        HashSet<string> visited,
        Dictionary<string, HashSet<string>> devicesAndOutputs)
    {
        if (current == "out")
        {
            if (visited.Contains("dac") && visited.Contains("fft"))
            {
                return 1;
            }

            return 0;
        }

        visited.Add(current);

        var sum = 0;
        foreach (var nextDevice in devicesAndOutputs[current])
        {
            sum += FindPathsToOutThatVisited(nextDevice, visited,
                devicesAndOutputs);
        }

        return sum;
    }


    // procedure DFS_iterative(G, v) is
    // let S be a stack
    //     S.push(v)
    //     while S is not empty do
    // v = S.pop()
    // if v is not labeled as discovered then
    // label v as discovered
    // for all edges from v to w in G.adjacentEdges(v) do 
    // S.push(w)

    private record Node(string Id);

    private static void SolvePartTwo(
        Dictionary<string, HashSet<string>> devicesAndOutputs)
    {
        var nodes = devicesAndOutputs.Select(n => new Node(n.Key)).ToHashSet();
        nodes.Add(new Node("out"));

        var devicesAndOutputsAsNodes = devicesAndOutputs.Select(pair =>
            new KeyValuePair<Node, HashSet<Node>>(
                nodes.Single(n => n.Id == pair.Key),
                pair.Value.Select(id => nodes.Single(n => n.Id == id))
                    .ToHashSet())).ToImmutableDictionary();

        const string startDevice = "svr";
        var paths = new List<List<Node>>();


        var queue = new Queue<List<Node>>();
        queue.Enqueue([nodes.Single(n => n.Id == startDevice)]);
        while (queue.Count > 0)
        {
            var path = queue.Dequeue();
            var current = path[^1];
            if (current.Id == "out")
            {
                if (path.Any(n => n.Id == "dac") &&
                    path.Any(n => n.Id == "fft"))
                {
                    paths.Add(path);
                }

                continue;
            }

            foreach (var nextDevice in devicesAndOutputsAsNodes[current])
            {
                var newPath = new List<Node>(path) { nextDevice };
                queue.Enqueue(newPath);
            }
        }

        var validPaths = paths.Count;

        Console.WriteLine($"Part Two: {validPaths}");
    }
}