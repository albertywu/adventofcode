// Day 3: scan for mul(a,b)/do()/don't() with a regex; part 2 honours the enable flag.
#include <bits/stdc++.h>
using namespace std;
int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    string s((istreambuf_iterator<char>(f)), istreambuf_iterator<char>());
    regex re(R"(mul\((\d{1,3}),(\d{1,3})\)|do\(\)|don't\(\))");
    long long p1 = 0, p2 = 0;
    bool on = true;
    for (sregex_iterator it(s.begin(), s.end(), re), end; it != end; ++it) {
        string t = (*it)[0];
        if (t == "do()") on = true;
        else if (t == "don't()") on = false;
        else {
            long long v = stoll((*it)[1]) * stoll((*it)[2]);
            p1 += v;
            if (on) p2 += v;
        }
    }
    printf("%lld\n%lld\n", p1, p2);
}
