#include <vector>
#include <string>

class Resource {
public:
    bool isIdle() const { return idle_; }
    void setIdle(bool value) { idle_ = value; }
private:
    bool idle_ = false;
};

class ResourcePool {
public:
    void release(Resource *res) {
        delete res;
        active_.erase(std::remove(active_.begin(), active_.end(), res), active_.end());
    }

    void reclaimIdle() {
        for (Resource *res : active_) {
            if (res->isIdle()) {
                delete res;
            }
        }
    }

private:
    std::vector<Resource *> active_;
};
