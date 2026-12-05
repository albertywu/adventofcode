// Count increases between values, and between sliding windows of 3 (compare a[i] vs a[i-3]).
#include <fstream>
#include <iostream>
#include <vector>
using namespace std;

int main(int argc, char** argv) {
    ifstream f(argc > 1 ? argv[1] : "input.txt");
    vector<long long> a;
    long long x;
    while (f >> x) a.push_back(x);
    auto count = [&](size_t k) {
        int c = 0;
        for (size_t i = k; i < a.size(); i++) c += a[i] > a[i - k];
        return c;
    };
    cout << count(1) << "\n" << count(3) << "\n";
}
