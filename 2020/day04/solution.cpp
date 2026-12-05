// Day 4: passports are blank-line separated key:value records; part 1 needs 7 fields, part 2 validates values.
#include <bits/stdc++.h>
using namespace std;

static bool digits(const string& s) {
    return !s.empty() && all_of(s.begin(), s.end(), [](char c) { return isdigit((unsigned char)c); });
}
static bool num(const string& s, int lo, int hi) {
    return digits(s) && s.size() < 9 && stoi(s) >= lo && stoi(s) <= hi;
}
static bool valid(const string& k, const string& s) {
    if (k == "byr") return num(s, 1920, 2002);
    if (k == "iyr") return num(s, 2010, 2020);
    if (k == "eyr") return num(s, 2020, 2030);
    if (k == "hgt") {
        if (s.size() < 3) return false;
        string n = s.substr(0, s.size() - 2), u = s.substr(s.size() - 2);
        if (u == "cm") return num(n, 150, 193);
        if (u == "in") return num(n, 59, 76);
        return false;
    }
    if (k == "hcl")
        return s.size() == 7 && s[0] == '#' &&
               all_of(s.begin() + 1, s.end(), [](char c) { return isdigit((unsigned char)c) || (c >= 'a' && c <= 'f'); });
    if (k == "ecl") {
        for (const char* e : {"amb", "blu", "brn", "gry", "grn", "hzl", "oth"})
            if (s == e) return true;
        return false;
    }
    if (k == "pid") return s.size() == 9 && digits(s);
    return false;
}

int main(int argc, char** argv) {
    ifstream in(argc > 1 ? argv[1] : "input.txt");
    const vector<string> keys = {"byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"};
    int p1 = 0, p2 = 0;
    map<string, string> f;
    auto flush = [&]() {
        if (f.empty()) return;
        bool ok1 = true, ok2 = true;
        for (auto& k : keys) {
            if (!f.count(k)) { ok1 = ok2 = false; break; }
            if (!valid(k, f[k])) ok2 = false;
        }
        p1 += ok1;
        p2 += ok2;
        f.clear();
    };
    string line;
    while (getline(in, line)) {
        if (line.empty()) { flush(); continue; }
        istringstream ss(line);
        string tok;
        while (ss >> tok) f[tok.substr(0, tok.find(':'))] = tok.substr(tok.find(':') + 1);
    }
    flush();
    printf("%d\n%d\n", p1, p2);
}
