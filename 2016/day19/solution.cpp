// Part 1: circular linked list, each elf unlinks its neighbour. Part 2: the victim is "across"; keep a pointer
// to the node before it, which advances one step only when the circle size is odd.
#include <cstdio>
#include <fstream>
#include <vector>
using namespace std;

static vector<int> ring(int n) {
    vector<int> nxt(n);
    for (int i = 0; i < n; i++) nxt[i] = (i + 1) % n;
    return nxt;
}

static int part1(int n) {
    auto nxt = ring(n);
    int cur = 0;
    while (nxt[cur] != cur) {
        nxt[cur] = nxt[nxt[cur]];
        cur = nxt[cur];
    }
    return cur + 1;
}

static int part2(int n) {
    if (n == 1) return 1;
    auto nxt = ring(n);
    int cur = 0, pre = n / 2 - 1;
    for (int size = n; size > 1; size--) {
        nxt[pre] = nxt[nxt[pre]];
        if (size % 2 == 1) pre = nxt[pre];
        cur = nxt[cur];
    }
    return cur + 1;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    int n; in >> n;
    printf("%d\n%d\n", part1(n), part2(n));
}
