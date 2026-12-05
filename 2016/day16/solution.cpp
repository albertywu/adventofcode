// Expand with the dragon curve, then checksum: the final checksum bit of each block of 2^k chars (2^k = largest
// power of two dividing the length) is 1 iff the block has an even number of ones.
#include <cstdio>
#include <fstream>
#include <string>
#include <vector>
using namespace std;

static string solve(const string& init, size_t length) {
    vector<unsigned char> a;
    for (char c : init) a.push_back(c - '0');
    while (a.size() < length) {
        size_t n = a.size();
        a.push_back(0);
        for (size_t i = n; i-- > 0;) a.push_back(1 - a[i]);
    }
    size_t block = length & (~length + 1);
    string out;
    for (size_t i = 0; i < length; i += block) {
        size_t ones = 0;
        for (size_t j = i; j < i + block; j++) ones += a[j];
        out += ones % 2 == 0 ? '1' : '0';
    }
    return out;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string init; in >> init;
    printf("%s\n%s\n", solve(init, 272).c_str(), solve(init, 35651584).c_str());
}
