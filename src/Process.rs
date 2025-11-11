use std::{cmp::{self, Ordering}, collections::VecDeque, ops::Add};
#[derive(PartialEq)]
pub struct Process {
    id: i32,
    resources: Vec<i32>
}

impl Process {
    fn Add(&self, other: &Self) -> Self {
        for (resource, otherResource) in self.resources.iter().zip(other.resources.iter()) {
            
        }
    }
}

impl PartialOrd for Process {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if(self.resources.len() != other.resources.len()) { return None } 
        //above are checks to ensure that the lengths are the same.

        let mut runNumber: i32 = 0;
        let mut firstComparison: Option<Ordering> = None;
        for (resource, otherResource) in self.resources.iter().zip(other.resources.iter()) {

            if(resource < otherResource) {
                if(firstComparison != Some(Ordering::Less) && runNumber > 0) {
                    firstComparison = None;
                    break;
                } else {
                    firstComparison = Some(Ordering::Less)
                }
            } else if(resource > otherResource) {
                if(firstComparison != Some(Ordering::Greater) && runNumber > 0) {
                    firstComparison = None;
                    break;
                } else {
                    firstComparison = Some(Ordering::Greater)
                }
            } else {
                if(firstComparison != Some(Ordering::Equal) && runNumber > 0) {
                    firstComparison = None;
                    break;
                } else {
                    firstComparison = Some(Ordering::Equal)
                }
            }

            runNumber += 1;
        }

        firstComparison
    }
}