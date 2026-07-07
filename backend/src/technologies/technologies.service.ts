import { Injectable } from '@nestjs/common';
import { CreateTechnologyDto } from './dto/create-technology.dto';
import { UpdateTechnologyDto } from './dto/update-technology.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class TechnologiesService {
  constructor(private readonly prisma: PrismaService) {}

  create(createTechnologyDto: CreateTechnologyDto) {
    return this.prisma.technologie.create({
      data: createTechnologyDto,
    });
  }

  findAll() {
    return this.prisma.technologie.findMany();
  }

  findOne(id: number) {
    return this.prisma.technologie.findUnique({
      where: { id },
    });
  }

  update(id: number, updateTechnologyDto: UpdateTechnologyDto) {
    return this.prisma.technologie.update({
      where: { id },
      data: updateTechnologyDto,
    });
  }

  remove(id: number) {
    return this.prisma.technologie.delete({
      where: { id },
    });
  }
}
