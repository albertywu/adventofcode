// Brute force every ID in each range; check if the string is a block repeated twice (p1) or 2+ times (p2).
#include <bits/stdc++.h>
using namespace std;

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    string data, r;
    in >> data;
    stringstream ss(data);
    unsigned long long p1 = 0, p2 = 0;
    while (getline(ss, r, ',')) {
        size_t d = r.find('-');
        unsigned long long a = stoull(r.substr(0, d)), b = stoull(r.substr(d + 1));
        for (unsigned long long n = a; n <= b; n++) {
            string s = to_string(n);
            size_t L = s.size();
            if (L % 2 == 0 && s.compare(0, L / 2, s, L / 2, L / 2) == 0) p1 += n;
            for (size_t k = 1; k <= L / 2; k++) {
                if (L % k != 0) continue;
                bool ok = true;
                for (size_t i = k; i < L && ok; i++) ok = s[i] == s[i - k];
                if (ok) { p2 += n; break; }
            }
        }
    }
    printf("%llu\n%llu\n", p1, p2);
}
